import { bootstrapApplication } from "@angular/platform-browser";
import { provideRouter, withHashLocation } from '@angular/router';
import { importProvidersFrom } from '@angular/core';
import { AppComponent } from "./app/app.component";
import { FormsModule, ReactiveFormsModule } from '@angular/forms';  // <-- Import this
import { routes } from "./app/app.routes";
import { CommonModule, HashLocationStrategy, LocationStrategy } from "@angular/common";


bootstrapApplication(AppComponent, {
  providers: [
    importProvidersFrom(CommonModule, ReactiveFormsModule, FormsModule),
    provideRouter(routes, withHashLocation()),
    { provide: LocationStrategy, useClass: HashLocationStrategy },
  ]
}).catch(err => console.error(err));