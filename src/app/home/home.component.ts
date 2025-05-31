import { Component, OnInit, NgZone, OnDestroy, ViewChild } from '@angular/core';
import { HpoAutocompleteComponent } from '../hpoautocomplete/hpoautocomplete.component';
import { CommonModule } from '@angular/common';
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { invoke } from '@tauri-apps/api/core';
import { MaxoAutocompleteComponent } from "../maxoautocomplete/maxoautocomplete.component";
import { ConfigService } from '../services/config.service';
import { FormsModule } from '@angular/forms';


export interface TableRow {
  col1: string;
  col2: string;
}

@Component({
  selector: 'app-home',
  standalone: true,
  imports: [HpoAutocompleteComponent, MaxoAutocompleteComponent, CommonModule, FormsModule],
  templateUrl: './home.component.html',
  styleUrl: './home.component.scss'
})
export class HomeComponent implements OnInit, OnDestroy {

  constructor(private ngZone: NgZone, private configService: ConfigService) {}

  @ViewChild(MaxoAutocompleteComponent) maxo_component!: MaxoAutocompleteComponent;
  @ViewChild(HpoAutocompleteComponent) hpo_component!: HpoAutocompleteComponent;

  hpoLoaded: boolean = false;
  maxoLoaded: boolean = false;
  annotsLoaded: boolean = false;
  hpoMessage: string = "not initialized";
  maxoMessage: string = "not initialized";
  annotsMessage: string = "not initialized";
  addedTermMessage: string = '';
  showAddedTerm: boolean = false;

  selectedHpoTerm: string = "";
  selectedMaxoTerm: string = "";

  tableData: TableRow[] = [];
  
  unlisten: UnlistenFn | undefined;

  hpoInputString: string = '';

  selectedRelation: string =  "is_observable_through"; 
  // for the radio button, controls whether we also add annotations for the descendants of an HPO term
  includeDescendants: boolean= false;

  relationOptions: { label: string; value: string }[] = [
    { label: 'Observable', value: 'is_observable_through' },
    { label: 'Prenatal', value: 'is_prenatally_observable_through' },
  ];

  saveAnnotation() {
    this.configService.saveAnnotations();
    console.log("Saved annotations");
  }

  runQc(): void {
    console.log("Opening QC window...");
    let message = this.configService.doQc();
    console.log(message);
  }


  async ngOnInit() {
    listen('loadedHPO', (event) => {
      this.ngZone.run(() => {
        console.log('Received event:', event.payload);
        if (event.payload === "success") {
          this.hpoLoaded = true;
          this.hpoMessage = "loaded";
          this.configService.updateAnnotationStats();
        } else if (event.payload == "loading") {
          this.hpoMessage = "loading ...";
        } else {
          this.hpoLoaded = false;
          this.hpoMessage = "Could not load HPO";
        }
      });
    });
    listen('loadedMAxO', (event) => {
      this.ngZone.run(() => {
        console.log('Received event:', event.payload);
        if (event.payload === "success") {
          this.maxoLoaded = true;
          this.maxoMessage = "loaded";
          this.configService.updateAnnotationStats();
        } else if (event.payload == "loading") {
          this.maxoMessage = "loading ...";
        } else {
          this.maxoLoaded = false;
          this.maxoMessage = "Could not load HPO";
        }
      });
    });
    listen('loadedAnnots', (event) => {
      this.ngZone.run(() => {
        console.log('Received event:', event.payload);
        if (event.payload === "success") {
          this.annotsLoaded = true;
          this.annotsMessage = "loaded";
          this.configService.updateAnnotationStats();
        } else if (event.payload == "loading") {
          this.annotsMessage = "loading ...";
        } else {
          this.annotsLoaded = false;
          this.annotsMessage = "Could not load HPO";
        }
      });
    });
    listen('added_term', (event) => {
      this.ngZone.run(() => {
        this.addedTermMessage = String(event.payload);
        this.showAddedTerm = true;
        this.selectedMaxoTerm = '';
      });
    });
    this.unlisten = await listen('updateTable', (event) => {
      console.log('Event received:', event);
      if (event.payload && typeof event.payload === 'object') {
        this.updateTable(event.payload as any);
      }
    });
  }
  

  async loadHpo() {
    try {
      await invoke("load_hpo");
    } catch (error) {
      console.error("Failed to call load_hpo:", error);
      this.hpoMessage = "Error calling load_hpo";
    }  finally {
      this.configService.updateAnnotationStats();
    }
  }

  async loadMaxo() {
    try {
      await invoke("load_maxo");
    } catch (error) {
      console.error("Failed to call load_maxo:", error);
      this.hpoMessage = "Error calling load_maxo";
    } finally {
      this.configService.updateAnnotationStats();
    }
  }

  async loadMaxoDiagnosticAnnots() {
    try {
      console.log("Loading MAxO annotations")
      await invoke("load_annots");
    } catch (error) {
      console.error("Failed to call load_annots:", error);
      this.hpoMessage = "Error calling load_annots";
    } finally {
      this.configService.updateAnnotationStats();
    }
  }

  updateTable(data: string[][]) {
    if (
      Array.isArray(data) &&
      data.every(row => Array.isArray(row) && row.length === 2)
    ) {
      this.tableData = data.map(([col1, col2]) => ({ col1, col2 }));
    } else {
      console.warn('Invalid table data:', data);
      this.tableData = [];
    }
  }

  ngOnDestroy() {
    if (this.unlisten) this.unlisten();
  }

  submitAnnotation() {
    console.log("submitAnnotation", this.selectedHpoTerm,  this.selectedMaxoTerm, this.selectedRelation);
    try {
      this.configService.submitAnnotation(this.selectedHpoTerm,  this.selectedMaxoTerm, this.selectedRelation, this.includeDescendants);
      //this.selectedMaxoTerm = '';
      this.maxo_component.clearInput();
    } catch (error) {
      console.error("Failed to submit annotation:", error);
      this.hpoMessage = "Failed to submit annotation";
    } finally {
      this.configService.updateAnnotationStats();
    }
  }



  async getNextUnannotated() {
    try {
      console.log("Getting next unannotated HPO");
      this.hpo_component.clearInput();
      this.configService.getNextUnannotatedHpo().then(next_hpo => {
        this.hpoInputString = next_hpo.toString();
        this.selectedHpoTerm = this.hpoInputString;
      });
    } catch (error) {
      console.error("Failed to Getting next unannotated HPO", error);
      this.hpoMessage = "Error Getting next unannotated HPO";
      this.hpoInputString = '';
    } finally {
      this.configService.updateAnnotationStats();
    }
  }

  cleanupQc() {
    this.configService.cleanupQc();
  }

}
