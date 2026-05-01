import { Component, OnInit, NgZone, OnDestroy, signal, inject } from '@angular/core';
import { CommonModule } from '@angular/common';
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { invoke } from '@tauri-apps/api/core';
import { ConfigService } from '../services/config.service';

export interface TableRow {
  col1: string;
  col2: string;
}

@Component({
  selector: 'app-files',
  standalone: true,
  imports: [CommonModule],
  templateUrl: './files.component.html',
  styleUrl: './files.component.scss'
})
export class FilesComponent implements OnInit, OnDestroy {
    
    private unlisteners: UnlistenFn[] = [];
    private configService = inject(ConfigService);
    private ngZone = inject(NgZone);

    hpoMessage = this.configService.hpoMessage;
    maxoMessage = this.configService.maxoMessage;
    annotsMessage = this.configService.annotsMessage;
    tableData = this.configService.tableData;
   
    

  

  async ngOnInit() {
    this.unlisteners.push(await listen('loadedHPO', (event) => {
      this.ngZone.run(() => {
        this.hpoMessage.set(this.formatMessage(event.payload, "HPO"));
        this.configService.updateAnnotationStats();
      });
    }));
    this.unlisteners.push(await listen('loadedMAxO', (event) => {
      this.ngZone.run(() => {

        this.maxoMessage.set(this.formatMessage(event.payload, "MAxO"));
        this.configService.updateAnnotationStats();
      });
    }));
    this.unlisteners.push(await listen('loadedAnnots', (event) => {
      this.ngZone.run(() => {
        console.log("got annotate event", event);
        this.annotsMessage.set(this.formatMessage(event.payload, "MAxO annotations"));
        this.configService.updateAnnotationStats();
      });
    }));
    this.unlisteners.push(await listen('updateTable', (event) => {
        this.ngZone.run(() => {
            if (event.payload && Array.isArray(event.payload)) {
            const newData = (event.payload as string[][]).map(([col1, col2]) => ({ 
                col1, 
                col2 
            }));
            
            // Update the signal
            this.tableData.set(newData);
            }
        });
    }));

    // Initial refresh of stats
    this.configService.updateAnnotationStats();
  }

  private formatMessage(payload: any, type: string): string {
    if (payload === "failure") return `Could not load ${type}`;
    if (payload === "loading") return "loading...";
    return payload as string;
  }

  async loadHpo() {
    try {
      await this.configService.loadHpo();
    } catch (error) {
      console.error("Failed to call load_hpo:", error);
      this.hpoMessage.set("Error calling load_hpo");
    }  finally {
      this.configService.updateAnnotationStats();
    }
  }
  
 

  async loadMaxo() {
    try {
      await this.configService.loadMaxo();
    } catch (error) {
      console.error("Failed to call load_maxo:", error);
      this.maxoMessage.set("Error calling load_maxo");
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
      this.annotsMessage.set("Error calling load_annots");
    } finally {
      this.configService.updateAnnotationStats();
    }
  }

  ngOnDestroy() {
    this.unlisteners.forEach(fn => fn());
  }
}