import { Component, OnInit, NgZone, OnDestroy, ViewChild, signal, inject, effect } from '@angular/core';
import { HpoAutocompleteComponent } from '../hpoautocomplete/hpoautocomplete.component';
import { CommonModule } from '@angular/common';
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { MaxoAutocompleteComponent } from "../maxoautocomplete/maxoautocomplete.component";
import { ConfigService } from '../services/config.service';
import { FormsModule } from '@angular/forms';
import { NotificationService } from '../services/notification.service';
import { MaxoAnnotation } from '../models/model';
import { MatIconModule } from "@angular/material/icon";


export interface TableRow {
  col1: string;
  col2: string;
}

@Component({
  selector: 'app-annot',
  standalone: true,
  imports: [HpoAutocompleteComponent, MaxoAutocompleteComponent, CommonModule, FormsModule, MatIconModule],
  templateUrl: './annot.component.html',
  styleUrl: './annot.component.scss'
})
export class AnnotComponent implements OnInit, OnDestroy {


  constructor() {
     effect(() => {
      const hpo_selection = this.selectedHpoTerm();
      if (!hpo_selection) {
        this.hpoAnnotations.set([]);
        return;
      }
     // Assumes format "HP:0001234 - Label"
      const tid = hpo_selection.split("-")[0].trim();
      this.fetchAnnotations(tid);
    })
  }

  private configService = inject(ConfigService);
  private ngZone = inject(NgZone);

  @ViewChild(MaxoAutocompleteComponent) maxo_component!: MaxoAutocompleteComponent;
  @ViewChild(HpoAutocompleteComponent) hpo_component!: HpoAutocompleteComponent;
  notificationService = inject(NotificationService)


  addedTermMessage: string = '';
  showAddedTerm: boolean = false;
  lastMaxoTerm: string = '';

  selectedHpoTerm = signal<string|null>(null);
  selectedMaxoTerm = signal("");


  
  unlisten: UnlistenFn | undefined;

  hpoInputString = signal('');
  readonly default_relation: string = "is_observable_through";
  selectedRelation: string =  this.default_relation; 
  // for the radio button, controls whether we also add annotations for the descendants of an HPO term
  includeDescendants: boolean= false;

  relationOptions: { label: string; value: string }[] = [
    { label: 'Observable', value: 'is_observable_through' },
    { label: 'Prenatal', value: 'is_prenatally_observable_through' },
  ];

  saveAnnotation() {
    this.configService.saveAnnotations();
    this.notificationService.showSuccess("Saved annotations");
  }

  async runQc(): Promise<void> {
    console.log("Opening QC window...");
    try{
        const message = await this.configService.doQc();
        this.notificationService.showSuccess(`${message}`);
    } catch(error) {
      this.notificationService.showError(`${error}`);
    }
  }


  async ngOnInit() {
    listen('added_term', (event) => {
      this.ngZone.run(() => {
        this.addedTermMessage = String(event.payload);
        this.showAddedTerm = true;
        this.selectedMaxoTerm.set('');
      });
    });
    listen('clear_gui', (event) => {
      this.ngZone.run(() => {
        let what_to_clear = String(event.payload);
        if (what_to_clear == "hpo&maxo") {
          this.clearHpo();
          this.clearMaxo();
        } else if (what_to_clear == "descendants") {
          this.clearDescendants();
          this.clearPrenatal();
        }
      });

    });
    
  }

  clearMaxo() {
    this.ngZone.run(() => {
      this.maxo_component.clearInput();
      this.selectedMaxoTerm.set('');;
    });
  }

  onSelectedHpo($event: string) {
    this.selectedHpoTerm.set($event);
  }

  resetHpo() {
    this.selectedHpoTerm.set(null);
}

  clearHpo() {
    this.ngZone.run(() => {
      this.hpo_component.clearInput();
      this.hpoInputString.set('');
       this.selectedHpoTerm.set(null);
    });
  }

  clearDescendants() {
    this.ngZone.run(() => {
      this.includeDescendants = false;
    });
  }

  clearPrenatal() {
    this.ngZone.run(() => {
      this.selectedRelation = this.default_relation;
    })
  }

  hpoAnnotations = signal<MaxoAnnotation[]>([]);
  isSearching = signal<boolean>(false);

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

  deleteAnnotation(_t25: MaxoAnnotation) {
    this.notificationService.showError("Delete annotation not implemented")
  }

  

  ngOnDestroy() {
    if (this.unlisten) this.unlisten();
  }

  submitAnnotation() {
    console.log("submitAnnotation", this.selectedHpoTerm(),  this.selectedMaxoTerm(), this.selectedRelation);
    const hpoTerm = this.selectedHpoTerm();
    if (!hpoTerm) {
      this.notificationService.showError("Cannot submit annotation with null HPO term");
      return;
    }
    try {
      this.configService.submitAnnotation(hpoTerm,  this.selectedMaxoTerm(), this.selectedRelation, this.includeDescendants);
      this.lastMaxoTerm = this.selectedMaxoTerm();
      this.selectedMaxoTerm.set('');
      this.maxo_component.clearInput();
    } catch (error) {
      this.notificationService.showError(`Failed to submit annotation: ${error}.`);
    } finally {
      this.configService.updateAnnotationStats();
    }
  }



  async getNextUnannotated() {
    try {
      console.log("Getting next unannotated HPO");
      this.hpo_component.clearInput();
      const next_hpo = await this.configService.getNextUnannotatedHpo();
      this.ngZone.run(() => {
        this.hpoInputString.set(next_hpo.toString());
        this.selectedHpoTerm.set(this.hpoInputString());
      });
    } catch (error) {
        this.notificationService.showError(`Failed to Getting next unannotated HPO ${error}.`);
        this.hpoInputString.set('');
   
    } finally {
      this.configService.updateAnnotationStats();
    }
  }

  /* Skip an HPO term that we cannot now annotate - we need a new MAXO term for instance. */
  skipHpo() {
    const hpoTerm = this.selectedHpoTerm();
    if (! hpoTerm) {
      this.notificationService.showError("Attempt to skip null HPO term");
      return;
    }
    this.configService.set_not_annotated_hpo(hpoTerm);
  }

  cleanupQc() {
    this.configService.cleanupQc();
  }

  useLastMAxO() {
      console.log("Use last maxo: ", this.lastMaxoTerm);
      this.maxo_component.control.setValue(this.lastMaxoTerm);
  }

  setClinicalAssessmentMAxO() {
      const clinicalAssessment = "clinical assessment"
      this.maxo_component.control.setValue(clinicalAssessment);
  }

}
