import { Component, OnInit, NgZone, OnDestroy } from '@angular/core';
import { HpoloaderComponent } from '../components/hpoloader/hpoloader.component';
import { PhetoolsloaderComponent } from "../components/phetoolsloader/phetoolsloader.component";
import { HpoAutocompleteComponent } from '../hpoautocomplete/hpoautocomplete.component';
import { CommonModule } from '@angular/common';
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { invoke } from '@tauri-apps/api/core';
import { MaxoAutocompleteComponent } from "../maxoautocomplete/maxoautocomplete.component";
import { ConfigService } from '../services/config.service';


export interface TableRow {
  col1: string;
  col2: string;
}

@Component({
  selector: 'app-home',
  standalone: true,
  imports: [HpoAutocompleteComponent, HpoloaderComponent, PhetoolsloaderComponent, MaxoAutocompleteComponent, CommonModule],
  templateUrl: './home.component.html',
  styleUrl: './home.component.scss'
})
export class HomeComponent implements OnInit, OnDestroy {

  constructor(private ngZone: NgZone, private configService: ConfigService) {}

  hpoLoaded: boolean = false;
  maxoLoaded: boolean = false;
  annotsLoaded: boolean = false;
  hpoMessage: string = "not initialized";
  maxoMessage: string = "not initialized";
  annotsMessage: string = "not initialized";

  tableData: TableRow[] = [];
  
  unlisten: UnlistenFn | undefined;


 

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

}
