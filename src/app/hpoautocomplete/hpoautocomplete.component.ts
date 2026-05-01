import { Component, OnInit, Input, SimpleChanges, Output, EventEmitter, input, output, effect, model } from '@angular/core';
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
export class HpoAutocompleteComponent implements OnInit {
  control = new FormControl('');
  options: string[] = [];

  inputString = input<string>('');
  selected = output<string>();
  // value is a two-way signal
  value = model<string>('');

  constructor() {
    // 1. When the internal control changes (user types), update the signal
    this.control.valueChanges.subscribe(val => {
      this.value.set(val || '');
    });

    // 2. When the signal changes (parent sets it), update the internal control
    effect(() => {
      const externalValue = this.value();
      if (externalValue !== this.control.value) {
        this.control.setValue(externalValue, { emitEvent: false });
      }
    });
  }



  ngOnInit(): void {
    this.control.valueChanges.pipe(
      startWith(''),
      debounceTime(300),
      switchMap((value) => {
        console.log('Typed value:', value);
        if (typeof value === 'string' && value.length > 2) {
          return from(invoke<string[]>('get_hpo_autocomplete_terms', { query: value }));
        }
        return of([]);
      })
    ).subscribe((suggestions) => {
      this.options = suggestions;
    });

    // Detect valid HPO term selection and send it to backend
    this.control.valueChanges.subscribe(value => {
      if (typeof value === 'string' && this.options.includes(value)) {
        const match = value.match(/^(HP:\d{7})/);
        if (match) {
          const hpoId = match[1];
          this.selected.emit(value); 
        }
      }
    });
  }

  clearInput() {
    this.control.reset();
  }
}
