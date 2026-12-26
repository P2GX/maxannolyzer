import { ask } from "@tauri-apps/plugin-dialog";
import { Component, OnInit, OnDestroy, signal, computed, inject, effect } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { MatIconModule } from "@angular/material/icon";
import { listen, UnlistenFn } from "@tauri-apps/api/event";

import { HpoAutocompleteComponent } from '../hpoautocomplete/hpoautocomplete.component';
import { MaxoAutocompleteComponent } from "../maxoautocomplete/maxoautocomplete.component";
import { ConfigService } from '../services/config.service';
import { NotificationService } from '../services/notification.service';
import { MaxoAnnotation, MaxoCoverage } from '../models/model';
import { AppStatusService } from '../services/app_status_service';
import { MoveFromParentComponent } from './move-from-parent.component';
import { TermContextComponent } from './term-context.component';

type CoverageColumn = 'label' | 'direct' | 'withSubterms';

@Component({
  selector: 'app-maxo-annot',
  standalone: true,
  imports: [HpoAutocompleteComponent, MaxoAutocompleteComponent, MoveFromParentComponent, TermContextComponent, CommonModule, FormsModule, MatIconModule],
  templateUrl: './maxoannot.component.html',
  styleUrl: './maxoannot.component.scss' // You can likely reuse annot.component.scss
})
export class MaxoAnnotComponent implements OnInit, OnDestroy {
  private configService = inject(ConfigService);
  private appStatus = inject(AppStatusService);
  private notificationService = inject(NotificationService);
  private unlisteners: UnlistenFn[] = [];
  readonly hasUnsaved = this.appStatus.hasUnsavedWork;

  // State Signals
  selectedMaxoTerm = signal<string>('');
  selectedHpoTerm = signal("");
  maxoAnnotations = signal<MaxoAnnotation[]>([]);
  isSearching = signal<boolean>(false);

  // Input Strings for Autocomplete
  maxoInputString = signal('');
  hpoInputString = signal('');

  // Form Options
  readonly default_relation: string = "is_observable_through";
  selectedRelation = signal(this.default_relation);
  includeDescendants = signal(false);

  // Coverage table: which diagnostic terms have few annotations
  showCoverage = signal(false);
  coverage = signal<MaxoCoverage[]>([]);
  coverageFilter = signal('');
  sortColumn = signal<CoverageColumn>('withSubterms');
  sortAscending = signal(true);
  coverageRows = computed(() => {
    const query = this.coverageFilter().trim().toLowerCase();
    const column = this.sortColumn();
    const sign = this.sortAscending() ? 1 : -1;
    return this.coverage()
      .filter(row => !query || row.label.toLowerCase().includes(query) || row.id.toLowerCase().includes(query))
      .sort((a, b) => {
        const byColumn = column === 'label' ? a.label.localeCompare(b.label) : a[column] - b[column];
        // ties: fewest direct annotations first, then alphabetically
        return sign * byColumn || a.direct - b.direct || a.label.localeCompare(b.label);
      });
  });
  nUnused = computed(() => this.coverage().filter(row => row.withSubterms === 0).length);

  relationOptions = [
    { label: 'Observable', value: 'is_observable_through' },
    { label: 'Prenatal', value: 'is_prenatally_observable_through' },
  ];

  constructor() {
    // React to MAxO selection to fetch existing HPO links
    effect(() => {
      const maxoSelection = this.selectedMaxoTerm();
      if (!maxoSelection) {
        this.maxoAnnotations.set([]);
        return;
      }
      const mid = maxoSelection.split("-")[0].trim();
      this.fetchAnnotationsForMaxo(mid);
    });
  }

  async ngOnInit() {
    this.unlisteners.push(await listen('annotAdded', (event) => {
      this.notificationService.showSuccess(String(event.payload));
    }));
  }

  // --- Search & Fetch ---
  async fetchAnnotationsForMaxo(mid: string) {
    if (!mid) return;
    this.isSearching.set(true);

   try {
      const result = await this.configService.getAnnotsForMaxo(mid);
      this.maxoAnnotations.set(result);
    } catch (error) {
      this.maxoAnnotations.set([]);
      this.notificationService.showError(`Could not retrieve annotations for ${mid}.`);
    } finally {
      this.isSearching.set(false);
    }
  }

  // --- Coverage table ---
  async toggleCoverage() {
    this.showCoverage.update(shown => !shown);
    if (this.showCoverage()) await this.loadCoverage();
  }

  async loadCoverage() {
    try {
      this.coverage.set(await this.configService.getMaxoCoverage());
    } catch (error) {
      this.coverage.set([]);
      this.showCoverage.set(false);
      this.notificationService.showError(`Could not count annotations: ${error}`);
    }
  }

  sortBy(column: CoverageColumn) {
    if (this.sortColumn() === column) {
      this.sortAscending.update(ascending => !ascending);
    } else {
      this.sortColumn.set(column);
      this.sortAscending.set(true);
    }
  }

  sortMark(column: CoverageColumn): string {
    if (this.sortColumn() !== column) return '';
    return this.sortAscending() ? '\u25B2' : '\u25BC';
  }

  ariaSort(column: CoverageColumn): string | null {
    if (this.sortColumn() !== column) return null;
    return this.sortAscending() ? 'ascending' : 'descending';
  }

  chooseFromCoverage(row: MaxoCoverage) {
    this.selectMaxo(row);
    this.showCoverage.set(false);
  }

  selectMaxo(row: MaxoCoverage) {
    const term = `${row.id} - ${row.label}`;
    this.maxoInputString.set(term);
    this.selectedMaxoTerm.set(term);
  }

  /** Annotations were moved from a parent term to the selected one */
  async onMoved() {
    const mid = this.selectedMaxoTerm().split("-")[0].trim();
    await this.fetchAnnotationsForMaxo(mid);
    if (this.showCoverage()) await this.loadCoverage();
  }

  // --- Selection Handlers ---
  onSelectedMaxo($event: string) {
    this.selectedMaxoTerm.set($event);
  }

  onSelectedHpo($event: string) {
    this.selectedHpoTerm.set($event);
  }

  resetMaxo() {
    this.selectedMaxoTerm.set('');
    this.maxoInputString.set('');
  }

  // --- Actions ---
  async submitAnnotation() {
    const maxo = this.selectedMaxoTerm();
    const hpo = this.selectedHpoTerm();

    if (!maxo || !hpo) {
      this.notificationService.showError("Both MAxO and HPO terms must be selected.");
      return;
    }

    try {
      // Reuse the same submit logic as the original component
      const mid = await this.configService.submitAnnotation(hpo, maxo, this.selectedRelation(), this.includeDescendants());

      // Clear HPO but keep MAxO selected to add more HPOs to it
      this.selectedHpoTerm.set('');
      this.hpoInputString.set('');

      // Refresh the table
      const cleanMid = maxo.split("-")[0].trim();
      this.fetchAnnotationsForMaxo(cleanMid);
      if (this.showCoverage()) await this.loadCoverage();
      this.notificationService.showSuccess("Linked HPO to MAxO term");
      await this.appStatus.updateAnnotationStats();
    } catch (error) {
      this.notificationService.showError(`Failed: ${error}`);
    }
  }

    async saveAnnotation() {
      try {
        await this.configService.saveAnnotations();
        this.notificationService.showSuccess("Saved annotations");
      await this.appStatus.updateAnnotationStats();
      } catch (error) {
        this.notificationService.showError(`NOT saved: ${error}`);
      }
    }

  async deleteAnnotation(annot: MaxoAnnotation) {
    const confirmed = await ask(
      `Delete the annotation ${annot.hpoLabel} \u2192 ${annot.maxoLabel}?`,
      { title: "Delete annotation", kind: "warning" }
    );
    if (!confirmed) return;
    try {
      await this.configService.deleteAnnotation(annot);
      await this.fetchAnnotationsForMaxo(annot.maxoId);
      if (this.showCoverage()) await this.loadCoverage();
      await this.appStatus.updateAnnotationStats();
      this.notificationService.showSuccess("Annotation deleted. Press Save to keep the change.");
    } catch (error) {
      this.notificationService.showError(`Could not delete: ${error}`);
    }
  }

  ngOnDestroy() {
    this.unlisteners.forEach(unlisten => unlisten());
  }
}