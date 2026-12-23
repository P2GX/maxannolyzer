import { Component, computed, inject, OnInit, signal } from '@angular/core';
import { DecimalPipe } from '@angular/common';
import { invoke } from '@tauri-apps/api/core';
import { NotificationService } from '../services/notification.service';

interface TermCount { id: string; label: string; count: number; }
interface SystemCount { id: string; label: string; annotations: number; annotatedTerms: number; totalTerms: number; }
interface Analysis {
  nAnnotations: number;
  byMaxo: TermCount[];
  bySystem: SystemCount[];
  maxoPerHpo: number[];
  mostAnnotatedHpo: TermCount[];
}

/* Geometry of the ranked MAxO chart, in SVG units */
const LEFT = 48, RIGHT = 952, TOP = 16, BASE = 330;
const N_CALLOUTS = 8, CALLOUT_X = 600, CALLOUT_STEP = 24;

/* A round number at or above the largest value, so that the gridlines are readable */
function niceMax(value: number): number {
  const step = Math.pow(10, Math.floor(Math.log10(Math.max(value, 1))));
  return [1, 2, 2.5, 5, 10].map(f => f * step).find(v => v >= value)!;
}

@Component({
  selector: 'app-analysis',
  standalone: true,
  imports: [DecimalPipe],
  templateUrl: './analysis.component.html',
  styleUrl: './analysis.component.scss'
})
export class AnalysisComponent implements OnInit {
  private notificationService = inject(NotificationService);

  data = signal<Analysis | null>(null);
  problem = signal('');
  topOnly = signal(false);
  hovered = signal<number | null>(null);

  readonly left = LEFT;
  readonly right = RIGHT;
  readonly base = BASE;

  maxoMax = computed(() => niceMax(this.data()?.byMaxo[0]?.count ?? 1));
  gridlines = computed(() => [0, 0.25, 0.5, 0.75, 1].map(f => ({
    value: f * this.maxoMax(),
    y: BASE - f * (BASE - TOP)
  })));

  maxoBars = computed(() => {
    const all = this.data()?.byMaxo ?? [];
    const shown = this.topOnly() ? all.slice(0, 40) : all;
    const slot = (RIGHT - LEFT) / Math.max(shown.length, 1);
    const gap = Math.min(2, slot * 0.25);
    return shown.map((term, i) => {
      const height = (term.count / this.maxoMax()) * (BASE - TOP);
      return { term, x: LEFT + i * slot, slot, width: slot - gap, y: BASE - height, height };
    });
  });

  /* Labels for the tallest bars, stacked at the upper right, each with a line to its bar */
  callouts = computed(() => this.maxoBars().slice(0, N_CALLOUTS).map((bar, i) => ({
    bar,
    index: i,
    x: CALLOUT_X,
    y: TOP + 8 + i * CALLOUT_STEP,
  })));

  hoveredBar = computed(() => {
    const i = this.hovered();
    return i === null ? null : this.maxoBars()[i] ?? null;
  });

  systemMax = computed(() => Math.max(1, ...(this.data()?.bySystem ?? []).map(s => s.annotations)));

  histogram = computed(() => {
    const counts = this.data()?.maxoPerHpo ?? [];
    const max = Math.max(1, ...counts);
    return counts.map((terms, n) => ({ n, terms, percent: (terms / max) * 100 }));
  });

  async ngOnInit() {
    try {
      this.data.set(await invoke<Analysis>('get_analysis'));
    } catch (error) {
      this.problem.set(`${error}`);
    }
  }

  /* Tab-separated text pastes straight into a spreadsheet */
  async copyTable(header: string[], rows: (string | number)[][]) {
    const text = [header, ...rows].map(row => row.join('\t')).join('\n');
    try {
      await navigator.clipboard.writeText(text);
      this.notificationService.showSuccess(`Copied ${rows.length} rows`);
    } catch (error) {
      this.notificationService.showError(`Could not copy: ${error}`);
    }
  }

  copyMaxo() {
    this.copyTable(['maxo_id', 'maxo_label', 'n_hpo_terms'],
      this.data()!.byMaxo.map(t => [t.id, t.label, t.count]));
  }

  copySystems() {
    this.copyTable(['hpo_id', 'organ_system', 'annotations', 'annotated_terms', 'total_terms'],
      this.data()!.bySystem.map(s => [s.id, s.label, s.annotations, s.annotatedTerms, s.totalTerms]));
  }

  copyMostAnnotated() {
    this.copyTable(['hpo_id', 'hpo_label', 'n_maxo_terms'],
      this.data()!.mostAnnotatedHpo.map(t => [t.id, t.label, t.count]));
  }
}
