import { computed, inject, Injectable, NgZone, signal } from "@angular/core";
import { ConfigService } from "./config.service";
import { NotificationService } from "./notification.service";
import { defaultStatusDto, StatusDto } from "../models/settings-dto";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ask } from '@tauri-apps/plugin-dialog';
import { getCurrentWindow } from "@tauri-apps/api/window";
import { OrcidDialogComponent } from "../start/orcid-dialog.component";
import { MatDialog } from "@angular/material/dialog";


@Injectable({ providedIn: 'root' })
export class AppStatusService {
    private ngZone = inject(NgZone);
    private notificationService = inject(NotificationService);
    private configService = inject(ConfigService);
    private readonly appWindow = getCurrentWindow();
    private dialog = inject(MatDialog);

    hasUnsavedWork = signal(false);
    state = signal<StatusDto>(defaultStatusDto());
    orcidReady = computed(() => {
        const pattern = /^\d{4}-\d{4}-\d{4}-\d{3}[\dX]$/;
        const orc = this.state().biocuratorOrcid;
        if (! orc) return false;
        return pattern.test(orc);
    });

    constructor() {
        this.init();
        this.setupListeners();
        this.listen_close();
    }

    private async init() {
        try {
        const status: StatusDto = await invoke('get_status_dto');
        this.state.set(status);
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
    /*
    await listen("hpo-load-event", (event) => {
      const { status, message, data } = event.payload as { 
        status: 'loading' | 'success' | 'error' | 'cancel', 
        message?: string, 
        data?: StatusDto 
      };

      this.ngZone.run(() => {
        switch (status) {
          case 'loading':
            this.hpoLoading.set(true);
            break;
          case 'success':
            this.hpoLoading.set(false);
            if (data) {
              this.state.set(data);
            }
            this.configService.resetPtTemplate();
            break;
          case 'error':
            this.hpoLoading.set(false);
            this.notificationService.showError(message || 'Unknown error');
            break;
          case 'cancel':
            this.hpoLoading.set(false);
            break;
        }
      });
    });
    */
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
    dialogRef.afterClosed().subscribe(result => {
      if (!result) return;
      this.ngZone.run(async () => {
        try {
            this.state.update(currentStatus => ({
                ...currentStatus,
                biocuratorOrcid: result // Assuming result is string | null
            }));
        } catch(err) {
          this.notificationService.showError("Could not save ORCID");
        }
      });
    });
  }

    setOrcid(orcid: string|null): void {
        this.state.update(currentStatus => ({
            ...currentStatus,
            biocuratorOrcid: orcid 
        }));
    }

}

