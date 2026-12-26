import { Component, OnInit, computed, inject, signal } from '@angular/core';
import { MatIconModule } from '@angular/material/icon';
import { ask } from "@tauri-apps/plugin-dialog";

import { MaxoAutocompleteComponent } from "../maxoautocomplete/maxoautocomplete.component";
import { ConfigService } from '../services/config.service';
import { NotificationService } from '../services/notification.service';
import { AppStatusService } from '../services/app_status_service';
import { MaxoAnnotation, QueueKind, ReviewItem, ReviewQueue } from '../models/model';

const PAGE_SIZE = 20;

const RELATION_IDS: Record<string, string> = {
  observable: 'is_observable_through',
  prenatallyObservable: 'is_prenatally_observable_through',
};

@Component({
  selector: 'app-review',
  standalone: true,
  imports: [MaxoAutocompleteComponent, MatIconModule],
  templateUrl: './review.component.html',
  styleUrl: './review.component.scss'
})
export class ReviewComponent implements OnInit {
  private configService = inject(ConfigService);
  private appStatus = inject(AppStatusService);
  private notificationService = inject(NotificationService);
  readonly hasUnsaved = this.appStatus.hasUnsavedWork;

  kind = signal<QueueKind>('medicalAction');
  queue = signal<ReviewQueue | null>(null);
  loading = signal(false);
  busy = signal(false);
  filter = signal('');
  page = signal(0);

  /** HPO id of the term being edited */
  editing = signal('');
  maxoInput = signal('');
  newMaxo = signal('');
  relation = signal('is_observable_through');

  readonly queues = computed(() => {
    const q = this.queue();
    return [
      { kind: 'medicalAction' as QueueKind, label: 'Medical action only says nothing', count: q?.nMedicalAction },
      { kind: 'notDiagnostic' as QueueKind, label: 'Not a diagnostic procedure', count: q?.nNotDiagnostic },
      { kind: 'specialistOnly' as QueueKind, label: 'Only evaluations', count: q?.nSpecialistOnly },
    ];
  });

  matching = computed(() => {
    const query = this.filter().trim().toLowerCase();
    const items = this.queue()?.items ?? [];
    if (!query) return items;
    return items.filter(item => item.hpoLabel.toLowerCase().includes(query)
      || item.hpoId.toLowerCase().includes(query)
      || [...item.flagged, ...item.others].some(a => a.maxoLabel.toLowerCase().includes(query)));
  });
  nPages = computed(() => Math.max(1, Math.ceil(this.matching().length / PAGE_SIZE)));
  /** the page shrinks when the last term on it leaves the queue */
  currentPage = computed(() => Math.min(this.page(), this.nPages() - 1));
  shown = computed(() => this.matching().slice(this.currentPage() * PAGE_SIZE, (this.currentPage() + 1) * PAGE_SIZE));

  async ngOnInit() {
    await this.load();
  }

  async load() {
    const kind = this.kind();
    this.loading.set(true);
    try {
      const queue = await this.configService.getReviewQueue(kind);
      // ignore the answer if another queue has been chosen in the meantime
      if (kind === this.kind()) this.queue.set(queue);
    } catch (error) {
      this.queue.set(null);
      this.notificationService.showError(`Could not get the review list: ${error}`);
    } finally {
      this.loading.set(false);
    }
  }

  async chooseQueue(kind: QueueKind) {
    this.kind.set(kind);
    this.page.set(0);
    this.editing.set('');
    this.queue.update(q => q && { ...q, items: [] });
    await this.load();
  }

  setFilter(value: string) {
    this.filter.set(value);
    this.page.set(0);
  }

  edit(item: ReviewItem) {
    this.maxoInput.set('');
    this.newMaxo.set('');
    const prenatal = item.flagged.every(a => a.relation === 'prenatallyObservable');
    this.relation.set(prenatal ? 'is_prenatally_observable_through' : 'is_observable_through');
    this.editing.set(this.editing() === item.hpoId ? '' : item.hpoId);
  }

  async add(item: ReviewItem) {
    await this.change('Added the annotation', () => this.configService.submitAnnotation(
      `${item.hpoId} - ${item.hpoLabel}`, this.newMaxo(), this.relation(), false));
  }

  async replace(annot: MaxoAnnotation) {
    await this.change('Replaced the annotation', () => this.configService.replaceMaxoTerm(annot, this.newMaxo(), false));
  }

  async remove(annot: MaxoAnnotation) {
    const confirmed = await ask(
      `Delete the annotation ${annot.hpoLabel} \u2192 ${annot.maxoLabel}?`,
      { title: "Delete annotation", kind: "warning" }
    );
    if (!confirmed) return;
    await this.change('Deleted the annotation', () => this.configService.deleteAnnotation(annot));
  }

  relationId(annot: MaxoAnnotation): string {
    return RELATION_IDS[annot.relation];
  }

  private async change(done: string, action: () => Promise<unknown>) {
    this.busy.set(true);
    try {
      await action();
      this.maxoInput.set('');
      this.newMaxo.set('');
      this.notificationService.showSuccess(`${done}. Press Save to keep the change.`);
      await this.load();
      await this.appStatus.updateAnnotationStats();
    } catch (error) {
      this.notificationService.showError(`Failed: ${error}`);
    } finally {
      this.busy.set(false);
    }
  }

  async save() {
    try {
      await this.configService.saveAnnotations();
      this.notificationService.showSuccess("Saved annotations");
      await this.appStatus.updateAnnotationStats();
    } catch (error) {
      this.notificationService.showError(`NOT saved: ${error}`);
    }
  }
}
