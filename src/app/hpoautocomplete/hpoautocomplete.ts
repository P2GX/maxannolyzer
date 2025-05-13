import { Component, OnInit } from '@angular/core';
import { FormControl } from '@angular/forms';
import { debounceTime, switchMap, startWith, of } from 'rxjs';
import { invoke } from '@tauri-apps/api/core';

@Component({
  selector: 'app-hpoautocomplete',
  templateUrl: './hpoautocomplete.component.html'
})
export class HpoAutocompleteComponent implements OnInit {
  control = new FormControl('');
  options: string[] = [];

  ngOnInit(): void {
    this.control.valueChanges.pipe(
      startWith(''),
      debounceTime(300),
      switchMap((value) => {
        if (typeof value === 'string' && value.length > 3) {
          return invoke<string[]>('get_hpo_autocomplete_terms', { query: value });
        }
        return of([]);
      })
    ).subscribe((suggestions) => {
      this.options = suggestions;
    });
  }
}
