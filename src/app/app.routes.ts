import { Routes } from '@angular/router';
import { AnalysisComponent } from './analysis/analysis.component';
import { StartComponent } from './start/start.component';
import { BaseComponent } from './base/base.component';
import { FilesComponent } from './files/files.component';
import { AnnotComponent } from './hpoannot/annot.component';
import { StatusComponent } from './status/status.component';
import { MaxoAnnotComponent } from './maxoannot/maxoannot.component';
import { ReviewComponent } from './review/review.component';


export const routes: Routes = [
  {
    path: '',
    component: BaseComponent,
    children: [
      { path: 'start', component: StartComponent },
      { path: 'files', component: FilesComponent },
      { path: 'annot', component: AnnotComponent },
      { path: 'maxoannot', component: MaxoAnnotComponent },
      { path: 'review', component: ReviewComponent },
      { path: 'status', component: StatusComponent },
      { path: 'analysis', component: AnalysisComponent },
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
