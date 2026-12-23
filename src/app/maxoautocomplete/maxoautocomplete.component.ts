import { Component, effect, model, signal, OnInit, output } from '@angular/core';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { debounceTime, switchMap, startWith, of, from } from 'rxjs';
import { invoke } from '@tauri-apps/api/core';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatInputModule } from '@angular/material/input';
import { MatAutocompleteModule } from '@angular/material/autocomplete';
import { MatOptionModule } from '@angular/material/core'; // Needed for mat-option
import { MatCardModule } from '@angular/material/card';

@Component({
  selector: 'app-maxoautocomplete',
  standalone: true,
  templateUrl: './maxoautocomplete.component.html',
  imports: [
    ReactiveFormsModule,
    MatFormFieldModule,
    MatInputModule,
    MatAutocompleteModule,
    MatOptionModule,
    MatCardModule
  ]
})
export class MaxoAutocompleteComponent {
  control = new FormControl('');
  /* a signal, so that the list is redrawn when the results arrive */
  options = signal<string[]>([]);

  selected = output<string>();
  // value is a two-way signal
  value = model<string>('');

  constructor() {
    this.control.valueChanges.subscribe(v => this.value.set(v || ''));
    effect(() => {
      const externalValue = this.value();
      if (externalValue != this.control.value) {
        this.control.setValue(externalValue, {emitEvent: false});
      }
    });

    this.control.valueChanges.pipe(
      debounceTime(300),
      switchMap((query) => {
        if (query && query.length > 2) {
          return from(invoke<string[]>('get_maxo_autocomplete_terms', {query}));
        }
        return of([]);
      })
    ).subscribe(suggestions => this.options.set(suggestions));
  }
  
  onOptionSelected(event: any) {
    const selection = event.option.value;
    this.selected.emit(selection);
  }

  clearInput() {
    this.control.reset();
  }
}
