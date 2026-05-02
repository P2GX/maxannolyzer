import { Component, computed, inject, NgZone } from '@angular/core';
import {  RouterModule } from '@angular/router';
import { MatSidenavModule } from '@angular/material/sidenav';
import { MatListModule } from '@angular/material/list';
import { MatIconModule } from '@angular/material/icon';
import { MatButtonModule } from '@angular/material/button';
import { ConfigService } from '../services/config.service';
import { OrcidDialogComponent } from './orcid-dialog.component';
import { MatDialog } from '@angular/material/dialog';
import { NotificationService } from '../services/notification.service';
import { StatusComponent } from '../status/status.component';
import { AppStatusService } from '../services/app_status_service';


@Component({
  selector: 'app-start',
  standalone: true,
  imports: [
    RouterModule,
    MatSidenavModule,
    MatListModule,
    MatIconModule,
    MatButtonModule,
  ],
  templateUrl: './start.component.html',
  styleUrl: './start.component.scss'
})
export class StartComponent {
    configService = inject(ConfigService);
    
    private ngZone = inject(NgZone);
    notificationService = inject(NotificationService);
    statusService = inject(AppStatusService);
    readonly biocuratorOrcid = computed(() => this.statusService.state().biocuratorOrcid);
    readonly orcidOk = this.statusService.orcidReady;


    async setBiocuratorOrcid(): Promise<void> {
      this.statusService.openBiocuratorOrcidDialog();
    }
  
}