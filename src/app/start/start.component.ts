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
    private dialog = inject(MatDialog);
    private ngZone = inject(NgZone);
    notificationService = inject(NotificationService);
    readonly biocuratorOrcid = this.configService.orcidId;

  async setBiocuratorOrcid(): Promise<void>{
    const currentOrcid = this.biocuratorOrcid();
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
          await this.configService.saveCurrentOrcid(result);
        } catch(err) {
          this.notificationService.showError("Could not save ORCID");
        }
        
      });
    });
  }
}