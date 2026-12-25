import { ask } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { termRequestUrl } from "./term-request";
import { Component, OnInit, OnDestroy, signal, inject, effect } from '@angular/core';
import { HpoAutocompleteComponent } from '../hpoautocomplete/hpoautocomplete.component';
import { CommonModule } from '@angular/common';
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { MaxoAutocompleteComponent } from "../maxoautocomplete/maxoautocomplete.component";
import { ConfigService } from '../services/config.service';
import { FormsModule } from '@angular/forms';
import { NotificationService } from '../services/notification.service';
import { MaxoAnnotation } from '../models/model';
import { MatIconModule } from "@angular/material/icon";
import { AppStatusService } from '../services/app_status_service';




@Component({
  selector: 'app-annot',
  standalone: true,
  imports: [HpoAutocompleteComponent, MaxoAutocompleteComponent, CommonModule, FormsModule, MatIconModule],
  templateUrl: './annot.component.html',
  styleUrl: './annot.component.scss'
})
export class AnnotComponent implements OnInit, OnDestroy {
  private unlisteners: UnlistenFn[] = [];
  private configService = inject(ConfigService);
  private appStatus = inject(AppStatusService);
  notificationService = inject(NotificationService)


  showAddedTerm: boolean = false;
  lastMaxoTerm: string = '';

  selectedHpoTerm = signal<string>('');
  selectedMaxoTerm = signal("");
  hpoAnnotations = signal<MaxoAnnotation[]>([]);
  isSearching = signal<boolean>(false);


  unlisten: UnlistenFn | undefined;
  readonly hasUnsaved = this.appStatus.hasUnsavedWork;
  readonly progress = this.appStatus.hpoProgress;

  hpoInputString = signal('');
  maxoInputString = signal('');
  readonly default_relation: string = "is_observable_through";
  readonly prenatal_relation: string = "";
  selectedRelation = signal(this.default_relation);
  // for the radio button, controls whether we also add annotations for the descendants of an HPO term
  includeDescendants = signal(false);

  relationOptions: { label: string; value: string }[] = [
    { label: 'Observable', value: 'is_observable_through' },
    { label: 'Prenatal', value: 'is_prenatally_observable_through' },
  ];

  constructor() {
     effect(() => {
      const hpo_selection = this.selectedHpoTerm();
      this.selectedRelation.set(this.default_relation); // every new term starts as Observable
      this.replacing.set(null); // belongs to the previous phenotype
      this.requesting?.set(false);
      if (!hpo_selection) {
        this.hpoAnnotations.set([]);
        return;
      }
     // Assumes format "HP:0001234 - Label"
      const tid = hpo_selection.split("-")[0].trim();
      this.fetchAnnotations(tid);
    });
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




  async ngOnInit() {
     this.appStatus.updateAnnotationStats(); // the count may have changed on another page
     this.unlisteners.push(await listen('annotAdded', (event) => {
       this.notificationService.showSuccess(String(event.payload));
    }));
  }

  clearMaxo() {
     this.selectedMaxoTerm.set('');
  }

  onSelectedHpo($event: string) {
    this.selectedHpoTerm.set($event);
  }

  onSelectedMaxo($event: string) {
    console.log("onSelectedMaxo", $event);
    this.selectedMaxoTerm.set($event);
  }

  resetHpo() {
    this.selectedHpoTerm.set('');
}

  clearHpo() {
    this.hpoInputString.set('');
    this.selectedHpoTerm.set('');
  }

  clearDescendants() {
      this.includeDescendants.set(false);
  }

  clearPrenatal() {
      this.selectedRelation.set(this.default_relation);
  }



  async fetchAnnotations(tid: string) {
    if (!tid) return;
    this.isSearching.set(true);
    try {
      const result = await this.configService.getAnnotsForHpo(tid);
      const currentSelection = this.selectedHpoTerm();
      if (currentSelection && currentSelection.startsWith(tid)) {
        this.hpoAnnotations.set(result);
      }
    } catch (error) {
      this.hpoAnnotations.set([]);
      this.notificationService.showError(`Could not retrieve annotations for ${tid}:${error}.`)
    } finally {
      this.isSearching.set(false);
    }
  }

  /* the annotation whose MAxO term is being made more specific, and the choices */
  replacing = signal<{ annot: MaxoAnnotation; terms: string[] } | null>(null);
  replaceInDescendants = signal(false);

  async startReplace(annot: MaxoAnnotation) {
    try {
      const terms = await invoke<string[]>('get_maxo_descendants', { maxoId: annot.maxoId });
      if (terms.length === 0) {
        this.replacing.set(null);
        this.notificationService.showError(`${annot.maxoLabel} has no more specific terms`);
        return;
      }
      this.replaceInDescendants.set(false);
      this.replacing.set({ annot, terms });
    } catch (error) {
      this.notificationService.showError(`${error}`);
    }
  }

  async replaceWith(newMaxo: string) {
    const current = this.replacing();
    if (!current) return;
    try {
      const n = await invoke<number>('replace_maxo_term', {
        annotation: current.annot, newMaxo, includeDescendants: this.replaceInDescendants()
      });
      this.replacing.set(null);
      this.lastMaxoTerm = newMaxo;
      await this.fetchAnnotations(current.annot.hpoId);
      await this.appStatus.updateAnnotationStats();
      this.notificationService.showSuccess(`Replaced ${n} annotation(s). Press Save to keep the change.`);
    } catch (error) {
      this.notificationService.showError(`Could not replace: ${error}`);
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
      await this.fetchAnnotations(annot.hpoId);
      await this.appStatus.updateAnnotationStats();
      this.notificationService.showSuccess("Annotation deleted. Press Save to keep the change.");
    } catch (error) {
      this.notificationService.showError(`Could not delete: ${error}`);
    }
  }



  ngOnDestroy() {
    if (this.unlisten) this.unlisten();
  }

  async submitAnnotation() {
    console.log(`submitAnnotation HPO=${this.selectedHpoTerm()} maxo=${this.selectedMaxoTerm()} relation=${this.selectedRelation}`);
    const hpoTerm = this.selectedHpoTerm();
    if (!hpoTerm) {
      this.notificationService.showError("Cannot submit annotation with null HPO term");
      return;
    }
    const maxoTerm = this.selectedMaxoTerm();
    if (! maxoTerm) {
      this.notificationService.showError("Cannot submit annotation with empty MAxO term");
      return;
    }
    try {
      const hpId = await this.configService.submitAnnotation(hpoTerm,  maxoTerm, this.selectedRelation(), this.includeDescendants());
      this.clearDescendants();
      this.selectedHpoTerm.set(hpoTerm);
      this.lastMaxoTerm = this.selectedMaxoTerm();
      this.selectedMaxoTerm.set('');
      this.maxoInputString.set('');
      this.fetchAnnotations(hpId);
      this.notificationService.showSuccess("Submitted annotation");
    } catch (error) {
      this.notificationService.showError(`Failed to submit annotation: ${error}.`);
    } finally {
      this.appStatus.updateAnnotationStats();
    }
  }



  async getNextUnannotated() {
    try {
      this.hpoInputString.set('');

      const next_hpo = await this.configService.getNextUnannotatedHpo();
      this.hpoInputString.set(next_hpo.toString());
      this.selectedHpoTerm.set(this.hpoInputString());
      console.log("OK set" , this.selectedHpoTerm());
    } catch (error) {
        this.notificationService.showError(`Failed to Getting next unannotated HPO ${error}.`);
        this.hpoInputString.set('');

    } finally {
      this.appStatus.updateAnnotationStats();
    }
  }

  /* Skip an HPO term that we cannot now annotate - we need a new MAXO term for instance. */
  async skipHpo() {
    const hpoTerm = this.selectedHpoTerm();
    if (! hpoTerm) {
      this.notificationService.showError("Attempt to skip null HPO term");
      return;
    }
    this.selectedHpoTerm.set('');
    await this.configService.omit_hpo(hpoTerm);
    await this.appStatus.updateAnnotationStats();
  }

  useLastMAxO() {
    if (!this.lastMaxoTerm) {
      this.notificationService.showError("No MAxO term has been submitted yet");
      return;
    }
    this.chooseMaxo(this.lastMaxoTerm);
  }

  setClinicalAssessmentMAxO() {
    this.chooseMaxo("MAXO:0000487 - clinical assessment");
  }

  /* Fill the search box AND record the selection, as clicking a suggestion does */
  private chooseMaxo(term: string) {
    this.maxoInputString.set(term);
    this.selectedMaxoTerm.set(term);
  }



  getHpoId(term: string): string {
    if (!term) return '';
    return term.split(' ')[0]; // Takes "HP:6001373" from the string
  }

   async copyHpoTerm(): Promise<void> {
    try {
      await navigator.clipboard.writeText(this.selectedHpoTerm());
      this.notificationService.showSuccess("Term copied to the clipboard");
    } catch (err) {
      this.notificationService.showError(`Could not copy the term: ${err}`);
    }
  }

   /* the new-term form is open while this is true */
  requesting = signal(false);
  skipAfterRequest = signal(true);
  /* skipped terms that still need an annotation; null while the list is closed */
  skipped = signal<string[] | null>(null);

  async openTermRequest(label: string, definition: string, parent: string) {
    if (!label.trim()) {
      this.notificationService.showError("Give the new term a label");
      return;
    }
    try {
      await openUrl(termRequestUrl(label.trim(), definition.trim(), parent.trim(), this.selectedHpoTerm()));
      this.requesting.set(false);
      if (this.skipAfterRequest()) {
        await this.skipHpo();
      }
    } catch (error) {
      this.notificationService.showError(`Could not open the MAxO tracker: ${error}`);
    }
  }

  async toggleSkipped() {
    if (this.skipped()) {
      this.skipped.set(null);
      return;
    }
    try {
      this.skipped.set(await invoke<string[]>("get_skipped_terms"));
    } catch (error) {
      this.notificationService.showError(`Could not list the skipped terms: ${error}`);
    }
  }

  openSkipped(term: string) {
    this.skipped.set(null);
    this.selectedHpoTerm.set(term);
  }

   async generatePrompt(): Promise<void> {
    const hpoLabel = this.selectedHpoTerm();
    if (!hpoLabel) {
      this.notificationService.showError("Cannot generate prompt without selected HPO term");
      return;
    }
    const promptTemplate = `You are a senior clinical geneticist and medical informaticist specializing in the Human Phenotype Ontology (HPO).

Task: For the HPO term ${hpoLabel}, identify the top 3 gold-standard diagnostic examinations used to clinically confirm or evaluate this phenotype.

Requirements:
1. Diagnostic Modality: Name the specific test (e.g., Dynamic Expiratory CT, Electromyography).

2. Clinical Rationale: Briefly explain why this is the preferred modality for this specific HPO term.

3. Evidence: Provide at least one peer-reviewed PMID reference supporting the use of this modality for this phenotype.`;
    try {
      await navigator.clipboard.writeText(promptTemplate);
      this.notificationService.showSuccess("Prompt copied to the clipboard");
    } catch (err) {
      this.notificationService.showError(`Could not copy the prompt: ${err}`);
    }
  }

 async replaceWithParent() {
    const currentHpo = this.selectedHpoTerm();
    if (! currentHpo) return;
    try {
      const parent = await this.configService.getParent(currentHpo);
      if (!parent) {
        this.notificationService.showError(`Could not retrieve parent for ${currentHpo}`);
        return;
      }
      this.selectedHpoTerm.set(parent);
    } catch (err) {
      this.notificationService.showError(`Could not replace by parent: ${err}`)
    }
  }

}
