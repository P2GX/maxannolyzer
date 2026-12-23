import { Component, output, effect, model, signal } from '@angular/core';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { debounceTime, switchMap, startWith, of, from } from 'rxjs';
import { invoke } from '@tauri-apps/api/core';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatInputModule } from '@angular/material/input';
import { MatAutocompleteModule } from '@angular/material/autocomplete';
import { MatOptionModule } from '@angular/material/core'; // Needed for mat-option
import { MatCardModule } from '@angular/material/card';

@Component({
  selector: 'app-hpoautocomplete',
  standalone: true,
  templateUrl: './hpoautocomplete.component.html',
  imports: [
    ReactiveFormsModule,
    MatFormFieldModule,
    MatInputModule,
    MatAutocompleteModule,
    MatOptionModule,
    MatCardModule
  ]
})
export class HpoAutocompleteComponent {
  value = model<string>(''); // Two-way signal
  selected = output<string>();
  
  control = new FormControl('');
  /* a signal, so that the list is redrawn when the results arrive */
  options = signal<string[]>([]);

  constructor() {
    // Keep the bidirectional sync between signal and control
    this.control.valueChanges.subscribe(val => this.value.set(val || ''));

    effect(() => {
      const externalValue = this.value();
      if (externalValue !== this.control.value) {
        this.control.setValue(externalValue, { emitEvent: false });
      }
    });

    // Handle the autocomplete logic reactively
    this.control.valueChanges.pipe(
      debounceTime(300),
      switchMap((query) => {
        if (query && query.length > 2) {
          return from(invoke<string[]>('get_hpo_autocomplete_terms', { query }));
        }
        return of([]);
      })
    ).subscribe(suggestions => this.options.set(suggestions));
  }

  // Called directly from the template when the user clicks an option
  onOptionSelected(event: any) {
    const selection = event.option.value;
    this.selected.emit(selection);
  }
}