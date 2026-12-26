import { Component, computed, effect, inject, input, output, signal, untracked } from '@angular/core';
import { ask } from "@tauri-apps/plugin-dialog";

import { ConfigService } from '../services/config.service';
import { NotificationService } from '../services/notification.service';
import { AppStatusService } from '../services/app_status_service';
import { MaxoAnnotation } from '../models/model';

interface ParentAnnotations {
  /** "id - label" */
  term: string;
  annotations: MaxoAnnotation[];
}

/** One move changes all rows with the same parent term, phenotype and relation */
function keyOf(annot: MaxoAnnotation): string {
  return `${annot.maxoId}|${annot.hpoId}|${annot.relation}`;
}

/** Lists the annotations of the parent term(s), so that they can be moved to the more specific term */
@Component({
  selector: 'app-move-from-parent',
  standalone: true,
  templateUrl: './move-from-parent.component.html',
  styleUrl: './move-from-parent.component.scss'
})
export class MoveFromParentComponent {
  private configService = inject(ConfigService);
  private appStatus = inject(AppStatusService);
  private notificationService = inject(NotificationService);

  /** the selected MAxO term as "id - label" */
  maxoTerm = input.required<string>();
  moved = output<void>();

  show = signal(false);
  parents = signal<ParentAnnotations[]>([]);
  filter = signal('');
  checked = signal<ReadonlySet<string>>(new Set());
  busy = signal(false);

  total = computed(() => this.parents().reduce((n, parent) => n + parent.annotations.length, 0));
  visible = computed(() => {
    const query = this.filter().trim().toLowerCase();
    return this.parents().map(parent => ({
      term: parent.term,
      annotations: parent.annotations.filter(a => !query
        || a.hpoLabel.toLowerCase().includes(query) || a.hpoId.toLowerCase().includes(query))
    }));
  });
  /** checked rows that are currently visible: rows hidden by the filter are never moved */
  selected = computed(() => this.visible()
    .flatMap(parent => parent.annotations)
    .filter(a => this.checked().has(keyOf(a))));

  constructor() {
    effect(() => {
      const term = this.maxoTerm();
      untracked(() => {
        this.filter.set('');
        this.load(term);
      });
    });
  }

  private async load(term: string) {
    this.checked.set(new Set());
    const id = term.split(" - ")[0].trim();
    try {
      const parents = await this.configService.getMaxoParents(id);
      const result = await Promise.all(parents.map(async parent => ({
        term: parent,
        annotations: (await this.configService.getAnnotsForMaxo(parent.split(" - ")[0]))
          .sort((a, b) => a.hpoLabel.localeCompare(b.hpoLabel))
      })));
      // ignore the answer if another term has been selected in the meantime
      if (term === this.maxoTerm()) this.parents.set(result);
    } catch (error) {
      this.parents.set([]);
      this.notificationService.showError(`Could not get the annotations of the parent terms: ${error}`);
    }
  }

  isChecked(annot: MaxoAnnotation): boolean {
    return this.checked().has(keyOf(annot));
  }

  allChecked(annotations: MaxoAnnotation[]): boolean {
    return annotations.length > 0 && annotations.every(a => this.isChecked(a));
  }

  setChecked(annotations: MaxoAnnotation[], value: boolean) {
    const next = new Set(this.checked());
    for (const annot of annotations) {
      if (value) next.add(keyOf(annot));
      else next.delete(keyOf(annot));
    }
    this.checked.set(next);
  }

  async moveSelected() {
    const rows = this.selected();
    const confirmed = await ask(
      `Move ${rows.length} annotation(s) to ${this.maxoTerm()}?`,
      { title: "Move annotations", kind: "warning" }
    );
    if (confirmed) await this.move(rows);
  }

  async move(annotations: MaxoAnnotation[]) {
    const term = this.maxoTerm();
    const unique = [...new Map(annotations.map(a => [keyOf(a), a])).values()];
    this.busy.set(true);
    let n = 0;
    try {
      for (const annot of unique) {
        await this.configService.replaceMaxoTerm(annot, term, false);
        n++;
      }
      this.notificationService.showSuccess(`Moved ${n} annotation(s). Press Save to keep the change.`);
    } catch (error) {
      this.notificationService.showError(`Moved ${n} of ${unique.length}, then failed: ${error}`);
    } finally {
      await this.load(term);
      await this.appStatus.updateAnnotationStats();
      this.busy.set(false);
      this.moved.emit();
    }
  }
}
