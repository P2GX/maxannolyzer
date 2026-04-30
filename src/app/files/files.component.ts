import { Component, OnInit, NgZone, OnDestroy } from '@angular/core';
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
  hpoMessage: string = "not initialized";
  maxoMessage: string = "not initialized";
  annotsMessage: string = "not initialized";
  tableData: TableRow[] = [];
  
  private unlisteners: UnlistenFn[] = [];

  constructor(private ngZone: NgZone, private configService: ConfigService) {}

  async ngOnInit() {
    // 1. Listen for HPO status
    this.unlisteners.push(await listen('loadedHPO', (event) => {
      this.ngZone.run(() => {
        this.hpoMessage = this.formatMessage(event.payload, "HPO");
        this.configService.updateAnnotationStats();
      });
    }));

    // 2. Listen for MAxO status
    this.unlisteners.push(await listen('loadedMAxO', (event) => {
      this.ngZone.run(() => {
        this.maxoMessage = this.formatMessage(event.payload, "MAxO");
        this.configService.updateAnnotationStats();
      });
    }));

    // 3. Listen for Annotation status
    this.unlisteners.push(await listen('loadedAnnots', (event) => {
      this.ngZone.run(() => {
        if (event.payload === "success") this.annotsMessage = "loaded";
        else if (event.payload === "loading") this.annotsMessage = "loading...";
        else this.annotsMessage = "Error loading annotations";
        this.configService.updateAnnotationStats();
      });
    }));

    // 4. Listen for Table Updates
    this.unlisteners.push(await listen('updateTable', (event) => {
      this.ngZone.run(() => {
        if (event.payload && Array.isArray(event.payload)) {
          this.tableData = (event.payload as string[][]).map(([col1, col2]) => ({ col1, col2 }));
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

  async loadHpo() { await invoke("load_hpo"); }
  async loadMaxo() { await invoke("load_maxo"); }
  async loadAnnots() { await invoke("load_annots"); }

  ngOnDestroy() {
    this.unlisteners.forEach(fn => fn());
  }
}