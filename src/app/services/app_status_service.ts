import { computed, inject, Injectable, NgZone, OnDestroy, signal } from "@angular/core";
import { NotificationService } from "./notification.service";
import { defaultStatusDto, StatusDto } from "../models/settings-dto";
import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { ask } from '@tauri-apps/plugin-dialog';
import { getCurrentWindow } from "@tauri-apps/api/window";
import { OrcidDialogComponent } from "../start/orcid-dialog.component";
import { MatDialog } from "@angular/material/dialog";
import { TableRow } from "../files/files.component";


@Injectable({ providedIn: 'root' })
export class AppStatusService implements OnDestroy {
    private ngZone = inject(NgZone);
    private notificationService = inject(NotificationService);
    private readonly appWindow = getCurrentWindow();
    private dialog = inject(MatDialog);
    private unlisteners: UnlistenFn[] = [];

    descriptiveStatsTableData = signal<TableRow[]>([]);

    hasUnsavedWork = signal(false);
    state = signal<StatusDto>(defaultStatusDto());
    hpoMessage = computed(() => {
      const { hpoLoaded, hpoVersion } = this.state();
      return hpoLoaded && hpoVersion ? `HPO: version ${hpoVersion}` : "Not initialized";
    });

    maxoMessage = computed(() => {
      const { maxoLoaded, maxoVersion } = this.state();
      return maxoLoaded && maxoVersion ? `MAxO: version ${maxoVersion}` : "Not initialized";
    });

    annotsMessage = computed(() => {
      const { annotsLoaded, nAnnots } = this.state();
      return annotsLoaded ? `Annotations: n=${nAnnots}` : "Not initialized";
    });

    orcidReady = computed(() => {
        const pattern = /^\d{4}-\d{4}-\d{4}-\d{3}[\dX]$/;
        const orc = this.state().biocuratorOrcid;
        return orc ?  pattern.test(orc) : false;
    });

    constructor() {
      this.init();
    }

    private async init() {
      this.updateStatus();
      this.setupListeners();
      this.listen_close();
    }

    private async updateStatus() {
      try {
        const status: StatusDto = await invoke('get_status_dto');
        this.ngZone.run(() => this.state.set(status));
        } catch (err) {
        console.error("Failed to fetch initial backend status", err);
        }
    }

   private async listen_close() {
        await listen("close-requested", async() => {
            console.log("Listen close");
            if (this.hasUnsavedWork()) {
            const confirmed = await ask("You have unsaved changes. Quit anyway?", {
                title: "Unsaved work",
                kind: "warning"
            });
            if (!confirmed) return;
            }
            await this.appWindow.destroy();
        });
    }

    private async setupListeners() {
      const events = ['loadedHPO', 'loadedMAxO', 'loadedAnnots'];
      for (const eventName of events) {
            const unlisten = await listen(eventName, () => {
                this.updateStatus(); // updateStatus handles the ngZone.run now
            });
            this.unlisteners.push(unlisten);
      }
      this.unlisteners.push(await listen('updateTable', (event) => {
        this.ngZone.run(() => {
          if (event.payload && Array.isArray(event.payload)) {
            const newData = (event.payload as string[][]).map(([col1, col2]) => ({ 
              col1, 
              col2 
            }));
            this.notificationService.showSuccess(`UPDATE TABLE ${newData}`);
          this.descriptiveStatsTableData.set(newData);
          }
        });
      }));
      this.updateAnnotationStats();
  }

     async saveCurrentOrcid(orcid: string): Promise<null> {
      try {
        await invoke<null>('save_biocurator_orcid',{  orcid  });
        this.setOrcid(orcid);
      } catch (err) {
        this.  notificationService.showError(`Could not set ORCID: ${err}.`);
        this.setOrcid(null);

      } finally {
        return null;
      }
     
  }

  async openBiocuratorOrcidDialog(): Promise<void>{
    const currentOrcid = this.state().biocuratorOrcid;
    const dialogRef = this.dialog.open(OrcidDialogComponent, {
      width: '500px',
      data: { 
        currentOrcid: currentOrcid
      }
    });
    dialogRef.afterClosed().subscribe(async (result) => {
      if (!result) return;
      await this.saveCurrentOrcid(result);
    });
  }

    setOrcid(orcid: string|null): void {
        this.state.update(currentStatus => ({
            ...currentStatus,
            biocuratorOrcid: orcid 
        }));
    }

    async updateAnnotationStats(): Promise<Record<string, string>> {
      return await invoke<Record<string, string>>('update_descriptive_stats');
    }

    ngOnDestroy() {
      this.unlisteners.forEach(fn => fn());
    }

}

