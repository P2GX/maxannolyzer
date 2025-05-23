import { Component, OnInit, NgZone } from '@angular/core';
import { HpoloaderComponent } from '../components/hpoloader/hpoloader.component';
import { PhetoolsloaderComponent } from "../components/phetoolsloader/phetoolsloader.component";
import { HpoAutocompleteComponent } from '../hpoautocomplete/hpoautocomplete.component';

import { listen } from "@tauri-apps/api/event";
import { invoke } from '@tauri-apps/api/core';
import { MaxoAutocompleteComponent } from "../maxoautocomplete/maxoautocomplete.component";


@Component({
  selector: 'app-home',
  standalone: true,
  imports: [HpoAutocompleteComponent, HpoloaderComponent, PhetoolsloaderComponent, MaxoAutocompleteComponent],
  templateUrl: './home.component.html',
  styleUrl: './home.component.scss'
})
export class HomeComponent implements OnInit {
  hpoLoaded: boolean = false;
  maxoLoaded: boolean = false;
  annotsLoaded: boolean = false;
  hpoMessage: string = "not initialized";
  maxoMessage: string = "not initialized";
  annotsMessage: string = "not initialized";

  constructor(private ngZone: NgZone) {}

  ngOnInit() {
    listen('loadedHPO', (event) => {
      this.ngZone.run(() => {
        console.log('Received event:', event.payload);
        if (event.payload === "success") {
          this.hpoLoaded = true;
          this.hpoMessage = "loaded";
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
        } else if (event.payload == "loading") {
          this.annotsMessage = "loading ...";
        } else {
          this.annotsLoaded = false;
          this.annotsMessage = "Could not load HPO";
        }
      });
    });
  }
  

  async loadHpo() {
    try {
      await invoke("load_hpo");
    } catch (error) {
      console.error("Failed to call load_hpo:", error);
      this.hpoMessage = "Error calling load_hpo";
    }
  }

  async loadMaxo() {
    try {
      await invoke("load_maxo");
    } catch (error) {
      console.error("Failed to call load_maxo:", error);
      this.hpoMessage = "Error calling load_maxo";
    }
  }

  async loadMaxoDiagnosticAnnots() {
    try {
      await invoke("load_maxo");
    } catch (error) {
      console.error("Failed to call load_annots:", error);
      this.hpoMessage = "Error calling load_annots";
    }
  }

}
