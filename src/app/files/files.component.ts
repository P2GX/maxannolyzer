import { Component, OnInit, NgZone, OnDestroy, signal, inject } from '@angular/core';
import { CommonModule } from '@angular/common';
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { invoke } from '@tauri-apps/api/core';
import { ConfigService } from '../services/config.service';
import { AppStatusService } from '../services/app_status_service';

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
    private appStatus = inject(AppStatusService);
    private ngZone = inject(NgZone);

    hpoMessage = this.appStatus.hpoMessage;
    maxoMessage = this.appStatus.maxoMessage;
    annotsMessage = this.appStatus.annotsMessage;
    tableData = this.configService.tableData;

    async ngOnInit() {
      this.unlisteners.push(await listen('updateTable', (event) => {
          this.ngZone.run(() => {
              if (event.payload && Array.isArray(event.payload)) {
              const newData = (event.payload as string[][]).map(([col1, col2]) => ({ 
                  col1, 
                  col2 
              }));
              this.tableData.set(newData);
              }
          });
      }));

      // Initial refresh of stats
      this.configService.updateAnnotationStats();
    }



  async loadHpo() {
    try {
      await this.configService.loadHpo();
    } catch (error) {
      console.error("Failed to call load_hpo:", error);
    }  finally {
      this.configService.updateAnnotationStats();
    }
  }
  
 

  async loadMaxo() {
    try {
      await this.configService.loadMaxo();
    } catch (error) {
      console.error("Failed to call load_maxo:", error);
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
    } finally {
      this.configService.updateAnnotationStats();
    }
  }

  ngOnDestroy() {
    this.unlisteners.forEach(fn => fn());
  }
}