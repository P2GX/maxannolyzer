import { Component, EventEmitter, OnInit, Output } from '@angular/core';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { debounceTime, switchMap, startWith, of } from 'rxjs';
import { invoke } from '@tauri-apps/api/core';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatInputModule } from '@angular/material/input';
import { MatAutocompleteModule } from '@angular/material/autocomplete';
import { MatOptionModule } from '@angular/material/core'; // Needed for mat-option
import { CommonModule } from '@angular/common'; // Needed for *ngFor, etc.
import { MatCardModule } from '@angular/material/card';

@Component({
  selector: 'app-maxoautocomplete',
  standalone: true,
  templateUrl: './maxoautocomplete.component.html',
  imports: [
    CommonModule,
    ReactiveFormsModule,
    MatFormFieldModule,
    MatInputModule,
    MatAutocompleteModule,
    MatOptionModule,
    MatCardModule
  ]
})
export class MaxoAutocompleteComponent implements OnInit {
  control = new FormControl('');
  options: string[] = [];

  @Output() selected = new EventEmitter<string>();

  ngOnInit(): void {
    this.control.valueChanges.pipe(
      startWith(''),
      debounceTime(300),
      switchMap((value) => {
        console.log('Typed value:', value);
        if (typeof value === 'string' && value.length > 3) {

          return invoke<string[]>('get_maxo_autocomplete_terms', { query: value });
        }
        return of([]);
      })
    ).subscribe((suggestions) => {
      this.options = suggestions;
    });

    // 2. Detect valid HPO term selection and send it to backend
    // 
    this.control.valueChanges.subscribe(value => {
      if (typeof value === 'string' && this.options.includes(value)) {
        const match = value.match(/^(MAXO:\d+)/);
        if (match) {
          const maxoId = match[1];
          this.selected.emit(value); 
          invoke('set_selected_maxo_term', { maxoTerm: maxoId })
            .then(() => console.log('Selected MAxO term sent:', maxoId))
            .catch(console.error);
        }
      }
    });
  }

  clearInput() {
    this.control.reset();
  }
}
