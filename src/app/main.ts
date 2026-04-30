import { bootstrapApplication } from '@angular/platform-browser';
import { CommonModule, HashLocationStrategy, LocationStrategy } from '@angular/common';
import { AppComponent } from './app.component';
import { ReactiveFormsModule, FormsModule } from '@angular/forms';
import { importProvidersFrom } from '@angular/core';
import { provideRouter } from '@angular/router';
import { routes } from './app.routes';


bootstrapApplication(AppComponent, {
    providers: [
    importProvidersFrom(CommonModule, ReactiveFormsModule, FormsModule),
    provideRouter(routes),
    { provide: LocationStrategy, useClass: HashLocationStrategy },
  ]
}).catch(err => console.error(err));
