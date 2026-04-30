import { Routes } from '@angular/router';
import { StartComponent } from './start/start.component';
import { BaseComponent } from './base/base.component';


export const routes: Routes = [
  {
    path: '',
    component: BaseComponent,
    children: [
      {
        path: 'start',
        component: StartComponent
      },
      {
        path: '', // Default child route (when you are just at /)
        redirectTo: 'start',
        pathMatch: 'full'
      }
    ]
  },
  {
    path: '**',
    redirectTo: '' // Send broken links back to the base
  }
];
