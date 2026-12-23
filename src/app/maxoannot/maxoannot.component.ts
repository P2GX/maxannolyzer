import { ask } from "@tauri-apps/plugin-dialog";
import { Component, OnInit, OnDestroy, signal, inject, effect } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { MatIconModule } from "@angular/material/icon";
import { listen, UnlistenFn } from "@tauri-apps/api/event";

import { HpoAutocompleteComponent } from '../hpoautocomplete/hpoautocomplete.component';
import { MaxoAutocompleteComponent } from "../maxoautocomplete/maxoautocomplete.component";
import { ConfigService } from '../services/config.service';
import { NotificationService } from '../services/notification.service';
import { MaxoAnnotation } from '../models/model';
import { AppStatusService } from '../services/app_status_service';

@Component({
  selector: 'app-maxo-annot',
  standalone: true,
  imports: [HpoAutocompleteComponent, MaxoAutocompleteComponent, CommonModule, FormsModule, MatIconModule],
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