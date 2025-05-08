import { Component, OnInit, inject } from '@angular/core';
import { CommonModule, NgIf, NgFor } from '@angular/common';

import { listen } from '@tauri-apps/api/event';
import { SettingsDto } from '../models/settings-dto';
import { NgZone } from '@angular/core';

@Component({
  selector: 'app-settings',
  standalone: true,
  imports: [CommonModule, NgIf, NgFor],
  templateUrl: './settings.component.html',
  styleUrls: ['./settings.component.scss']
})
export class SettingsComponent implements OnInit {
  settings: SettingsDto | null = null;
  private ngZone = inject(NgZone);

  ngOnInit(): void {
    listen<SettingsDto>('settings-data', (event) => {
      this.ngZone.run(() => {
        this.settings = event.payload;
      });
    });
  }

  keys(obj: object): string[] {
    return Object.keys(obj);
  }
}
