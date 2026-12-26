import { Component, effect, inject, input, output, signal, untracked } from '@angular/core';

import { ConfigService } from '../services/config.service';
import { NotificationService } from '../services/notification.service';
import { MaxoContext, MaxoCoverage } from '../models/model';

/** Definition, parent and child terms of the selected MAxO term */
@Component({
  selector: 'app-term-context',
  standalone: true,
  templateUrl: './term-context.component.html',
  styleUrl: './term-context.component.scss'
})
export class TermContextComponent {
  private configService = inject(ConfigService);
  private notificationService = inject(NotificationService);

  /** the selected MAxO term as "id - label" */
  maxoTerm = input.required<string>();
  /** reload the counts whenever this changes, e.g. after adding or moving annotations */
  refresh = input<unknown>();
  chosen = output<MaxoCoverage>();

  context = signal<MaxoContext | null>(null);

  constructor() {
    effect(() => {
      const term = this.maxoTerm();
      this.refresh();
      untracked(() => this.load(term));
    });
  }

  private async load(term: string) {
    try {
      const context = await this.configService.getMaxoContext(term.split(" - ")[0].trim());
      // ignore the answer if another term has been selected in the meantime
      if (term === this.maxoTerm()) this.context.set(context);
    } catch (error) {
      this.context.set(null);
      this.notificationService.showError(`Could not get information about ${term}: ${error}`);
    }
  }
}
