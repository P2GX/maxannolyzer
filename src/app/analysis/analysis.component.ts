import { Component, computed, inject, OnInit, signal } from '@angular/core';
import { DecimalPipe } from '@angular/common';
import { invoke } from '@tauri-apps/api/core';
import { save } from '@tauri-apps/plugin-dialog';
import { NotificationService } from '../services/notification.service';
import { Figure, Shape, textWidth, toPdf, toPng } from './chart-export';

interface TermCount { id: string; label: string; count: number; }
interface SystemCount { id: string; label: string; annotations: number; annotatedTerms: number; totalTerms: number; }
interface Analysis {
  nAnnotations: number;
  nHpoTerms: number;
  byMaxo: TermCount[];
  bySystem: SystemCount[];
  maxoPerHpo: number[];
  mostAnnotatedHpo: TermCount[];
}

/* Geometry of the ranked MAxO chart, in SVG units */
const LEFT = 48, RIGHT = 952, TOP = 16, BASE = 330;
const N_CALLOUTS = 8, CALLOUT_X = 600, CALLOUT_STEP = 24;

/* Colours of the exported figures, which are always drawn on white */
const SERIES = '#2a78d6', INK = '#1f2328', MUTED = '#656d76', GRID = '#d8dee4';
const MARGIN = 12; /* space above an exported figure */

type ChartName = 'maxo' | 'systems' | 'histogram';
type Format = 'png' | 'pdf';

const fmt = (value: number) => value.toLocaleString('en-US');

/* A line that ends in an arrow head at (x2, y2) */
function arrow(x1: number, y1: number, x2: number, y2: number): Shape[] {
  const angle = Math.atan2(y2 - y1, x2 - x1);
  const corner = (side: number): [number, number] =>
    [x2 - 6 * Math.cos(angle + side), y2 - 6 * Math.sin(angle + side)];
  return [
    { kind: 'line', x1, y1, x2, y2, stroke: MUTED, width: 0.75 },
    { kind: 'triangle', points: [[x2, y2], corner(0.45), corner(-0.45)], fill: MUTED },
  ];
}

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

  summary = computed(() => {
    const d = this.data();
    return d ? `${fmt(d.nAnnotations)} diagnostic annotations comprising ${fmt(d.nHpoTerms)} unique HPO terms `
      + `and ${fmt(d.byMaxo.length)} unique MAxO terms.` : '';
  });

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

  async exportChart(chart: ChartName, format: Format) {
    const names = { maxo: 'hpo-terms-per-maxo-term', systems: 'annotations-per-organ-system',
                    histogram: 'maxo-terms-per-hpo-term' };
    try {
      const path = await save({
        defaultPath: `${names[chart]}.${format}`,
        filters: [{ name: format.toUpperCase(), extensions: [format] }],
      });
      if (!path) return; // cancelled
      const figure = chart === 'maxo' ? this.maxoFigure()
        : chart === 'systems' ? this.systemsFigure() : this.histogramFigure();
      const bytes = format === 'png' ? await toPng(figure) : toPdf(figure);
      await invoke('save_figure', { path, data: Array.from(bytes) });
      this.notificationService.showSuccess(`Saved ${path}`);
    } catch (error) {
      this.notificationService.showError(`Could not export: ${error}`);
    }
  }

  private maxoFigure(): Figure {
    const shapes: Shape[] = [];
    let width = 960;
    for (const line of this.gridlines()) {
      const y = line.y + MARGIN;
      shapes.push({ kind: 'line', x1: LEFT, x2: RIGHT, y1: y, y2: y, stroke: GRID, width: 1 });
      shapes.push({ kind: 'text', x: LEFT - 6, y: y + 4, text: fmt(line.value), size: 11, fill: MUTED, anchor: 'end' });
    }
    for (const bar of this.maxoBars()) {
      shapes.push({ kind: 'rect', x: bar.x, y: bar.y + MARGIN, w: bar.width, h: bar.height, fill: SERIES });
    }
    for (const c of this.callouts()) {
      const label = `${c.bar.term.label} (${fmt(c.bar.term.count)})`;
      shapes.push(...arrow(c.x - 6, c.y + MARGIN, c.bar.x + c.bar.width / 2, c.bar.y - 1 + MARGIN));
      shapes.push({ kind: 'text', x: c.x, y: c.y + 4 + MARGIN, text: label, size: 12, fill: INK });
      width = Math.max(width, c.x + textWidth(label, 12) + 12); // long labels widen the page
    }
    return { width, height: BASE + MARGIN + 15, shapes };
  }

  private systemsFigure(): Figure {
    const d = this.data()!;
    const ROW = 22, barX = 340, barSpan = 420;
    const text = (x: number, y: number, value: string, fill = INK, anchor: 'start' | 'end' = 'start'): Shape =>
      ({ kind: 'text', x, y, text: value, size: 12, fill, anchor });
    const shapes: Shape[] = [
      text(12, MARGIN + 8, 'Organ system', MUTED),
      text(barX, MARGIN + 8, 'Annotations', MUTED),
      text(948, MARGIN + 8, 'Terms covered', MUTED, 'end'),
    ];
    d.bySystem.forEach((s, i) => {
      const top = MARGIN + 18 + i * ROW;
      const w = barSpan * s.annotations / this.systemMax();
      shapes.push(text(12, top + 14, s.label));
      shapes.push({ kind: 'rect', x: barX, y: top + 4, w, h: 12, fill: SERIES });
      shapes.push(text(barX + w + 6, top + 14, fmt(s.annotations)));
      shapes.push(text(948, top + 14, `${fmt(s.annotatedTerms)} of ${fmt(s.totalTerms)}`, INK, 'end'));
    });
    const bottom = MARGIN + 18 + d.bySystem.length * ROW;
    return { width: 960, height: bottom + 8, shapes };
  }

  private histogramFigure(): Figure {
    const columns = this.histogram();
    const base = MARGIN + 200, tallest = 180, slot = 936 / Math.max(columns.length, 1);
    const shapes: Shape[] = [
      { kind: 'line', x1: 12, x2: 948, y1: base, y2: base, stroke: GRID, width: 1 },
    ];
    columns.forEach((col, i) => {
      const middle = 12 + (i + 0.5) * slot;
      const height = Math.max(2, tallest * col.percent / 100);
      const w = Math.min(60, slot * 0.8);
      shapes.push({ kind: 'rect', x: middle - w / 2, y: base - height, w, h: height, fill: SERIES });
      shapes.push({ kind: 'text', x: middle, y: base - height - 6, text: fmt(col.terms), size: 12, fill: INK, anchor: 'middle' });
      shapes.push({ kind: 'text', x: middle, y: base + 18, text: `${col.n}`, size: 12, fill: INK, anchor: 'middle' });
    });
    return { width: 960, height: base + 30, shapes };
  }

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

  async copySummary() {
    try {
      await navigator.clipboard.writeText(this.summary());
      this.notificationService.showSuccess('Copied sentence');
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
