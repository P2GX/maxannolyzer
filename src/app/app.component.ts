import { Component } from '@angular/core';
import { CommonModule } from '@angular/common';

import { HpoloaderComponent } from "./components/hpoloader/hpoloader.component";
import { HomeComponent } from "./home/home.component";


@Component({
  selector: 'app-root',
  standalone: true,
  imports: [CommonModule, HpoloaderComponent, HomeComponent],
  templateUrl: './app.component.html',
  styleUrl: './app.component.css'
})
export class AppComponent {
  
}
