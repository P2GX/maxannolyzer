import { Component, computed, inject, signal } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';
import { ask } from '@tauri-apps/plugin-dialog';
import { MatIconModule } from '@angular/material/icon';
import { ConfigService } from '../services/config.service';
import { NotificationService } from '../services/notification.service';
import { KeyValuePipe} from '@angular/common';
import { QcReportEntry } from '../models/settings-dto';

interface TermChange {
  ontology: string; kind: 'label' | 'id' | 'obsolete' | 'unknown';
  oldId: string; oldLabel: string; newId: string | null; newLabel: string | null;
  consider: string[]; nAnnotations: number;
}
interface UpdateReport { nAnnotations: number; changes: TermChange[]; nMerged: number; }

@Component({
  selector: 'app-status',
  standalone: true,
  imports: [KeyValuePipe, MatIconModule],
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

  updates = signal<UpdateReport | null>(null);
  /* changes that can be made automatically, and those that need a decision */
  automatic = computed(() => this.updates()?.changes.filter(c => c.newId !== null) ?? []);
  manual = computed(() => this.updates()?.changes.filter(c => c.newId === null) ?? []);

  private async busy(action: () => Promise<void>) {
    this.isLoading.set(true);
    try {
      await action();
    } catch (error) {
      this.notificationService.showError(`${error}`);
    } finally {
      this.isLoading.set(false);
    }
  }

  private async refreshUpdates() {
    this.updates.set(await invoke<UpdateReport>('check_ontology_updates'));
  }

  checkUpdates() {
    return this.busy(() => this.refreshUpdates());
  }

  applyUpdates() {
    return this.busy(async () => {
      const n = await invoke<number>('apply_ontology_updates');
      this.notificationService.showSuccess(`Updated ${n} annotations. Press Save to write the file.`);
      await this.refreshUpdates();
    });
  }

  async deleteTerm(change: TermChange) {
    const confirmed = await ask(
      `Delete ${change.nAnnotations} annotation(s) of ${change.oldLabel} (${change.oldId})?`,
      { title: 'Delete annotations', kind: 'warning' });
    if (!confirmed) return;
    await this.busy(async () => {
      await invoke('delete_annotations_of_term', { termId: change.oldId });
      await this.refreshUpdates();
    });
  }

  save() {
    return this.busy(async () => {
      await this.configService.saveAnnotations();
      this.notificationService.showSuccess('Saved annotations');
    });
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