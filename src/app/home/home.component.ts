import { Component, OnInit, NgZone } from '@angular/core';
import { HpoloaderComponent } from '../components/hpoloader/hpoloader.component';
import { PhetoolsloaderComponent } from "../components/phetoolsloader/phetoolsloader.component";

import { listen } from "@tauri-apps/api/event";
import { invoke } from '@tauri-apps/api/core';


@Component({
  selector: 'app-home',
  standalone: true,
  imports: [HpoloaderComponent, PhetoolsloaderComponent],
  templateUrl: './home.component.html',
  styleUrl: './home.component.scss'
})
export class HomeComponent implements OnInit {
  hpoLoaded: boolean = false;
  hpoMessage: string = "not initialized";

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
  }
  

  async loadHpo() {
    try {
      await invoke("load_hpo");
    } catch (error) {
      console.error("Failed to call load_hpo:", error);
      this.hpoMessage = "Error calling load_hpo";
    }
  }

}
