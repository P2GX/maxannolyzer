import { Component, inject, signal } from '@angular/core';
import {  RouterModule } from '@angular/router';
import { MatSidenavModule } from '@angular/material/sidenav';
import { MatListModule } from '@angular/material/list';
import { MatIconModule } from '@angular/material/icon';
import { MatButtonModule } from '@angular/material/button';
import { MatTableModule } from '@angular/material/table';
import { ConfigService } from '../services/config.service';
import { NotificationService } from '../services/notification.service';
import { KeyValuePipe} from '@angular/common';
import { QcReportEntry } from '../models/settings-dto';

@Component({
  selector: 'app-status',
  standalone: true,
  imports: [
    KeyValuePipe,
    RouterModule,
    MatSidenavModule,
    MatListModule,
    MatIconModule,
    MatButtonModule,
    MatTableModule,
  ],
  templateUrl: './status.component.html',
  styleUrl: './status.component.scss'
})
export class StatusComponent {

  constructor() {
    console.log("StartComponent CTOR")
  }

  configService = inject(ConfigService);
  notificationService = inject(NotificationService);
  settings = signal<Record<string, string>>({});
  qcEntries = signal<QcReportEntry[]>([]);
  isLoading = signal(false);


   async runQc(): Promise<void> {
    console.log("Opening QC window...");
    this.isLoading.set(true);
    try{
        const results = await this.configService.doQc();
        this.qcEntries.set(results);
    } catch(error) {
      this.notificationService.showError(`${error}`);
    } finally {
        this.isLoading.set(false);
    }
  }

 async cleanupQc() {
     this.isLoading.set(true);
     try{
        const results = await this.configService.cleanupQc();
        this.qcEntries.set(results);
    } catch(error) {
      this.notificationService.showError(`${error}`);
    }  finally {
        this.isLoading.set(false);
    }
  }

  async openSettings() {
    try {
        const data = await this.configService.getAllSettings();
        if (! data) {
            this.notificationService.showError("Could not retrieve settings");
        } else {
            this.settings.set(data);
        }
    } catch(error) {
        this.notificationService.showError(`${error}`)
    }
  }
}