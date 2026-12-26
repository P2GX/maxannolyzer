import {  inject, Injectable, signal } from '@angular/core';
import { invoke } from "@tauri-apps/api/core";
import { MaxoAnnotation, MaxoCoverage, MaxoContext, QueueKind, ReviewQueue } from '../models/model';
import { AppSettings, QcReportEntry } from '../models/settings-dto';
import { TableRow } from '../files/files.component';
import { NotificationService } from './notification.service';

@Injectable({
  providedIn: 'root'
})
export class ConfigService {

  notificationService = inject(NotificationService);
  

  async loadMaxo(): Promise<void> {
    await invoke<void>('load_maxo');
  }

   async loadHpo(): Promise<void> {
    await invoke<void>('load_hpo');
  }

 

  

  async getNextUnannotatedHpo(): Promise<String> {
    return await invoke<string>("get_next_unannotated_hpo");
  }

  async submitAnnotation(hpoString: string, maxoString: string, relation: string, includeDescendants: boolean): Promise<string> {
    return await invoke<string>("submit_maxo_annotation", {
      hpoString, 
      maxoString,
      relation,
      includeDescendants
    });
  }

  async omit_hpo(hpoString: string): Promise<void> {
    console.log("Skipping (cannot annotate):", hpoString);
    try {
      await invoke<string>("omit_hpo", { hpoString });
      this.notificationService.showSuccess(`Added ${hpoString} to omit list.`);
    } catch (error) {
      this.notificationService.showSuccess(`Could not add ${hpoString} to omit list: ${error}.`);
    }
  }

  async doQc(): Promise<QcReportEntry[]> {
    return await invoke<QcReportEntry[]>("do_annotation_qc");
  }


  async saveAnnotations(): Promise<void> {
    return await invoke<void>("save_annotations");
  }

  async deleteAnnotation(annotation: MaxoAnnotation): Promise<void> {
    return await invoke<void>("delete_annotation", { annotation });
  }

  async getAnnotsForHpo(tid: string): Promise<MaxoAnnotation[]> {
    return await invoke<MaxoAnnotation[]>("get_annots_for_hpo", {tid: tid});
  }

  async getAnnotsForMaxo(tid: string): Promise<MaxoAnnotation[]> {
    return await invoke<MaxoAnnotation[]>("get_annots_for_maxo", {tid: tid});
  }

  async getMaxoCoverage(): Promise<MaxoCoverage[]> {
    return await invoke<MaxoCoverage[]>("get_maxo_coverage");
  }

  async getMaxoParents(maxoId: string): Promise<string[]> {
    return await invoke<string[]>("get_maxo_parents", { maxoId });
  }

  async replaceMaxoTerm(annotation: MaxoAnnotation, newMaxo: string, includeDescendants: boolean): Promise<number> {
    return await invoke<number>("replace_maxo_term", { annotation, newMaxo, includeDescendants });
  }

  async getMaxoContext(maxoId: string): Promise<MaxoContext> {
    return await invoke<MaxoContext>("get_maxo_context", { maxoId });
  }

  async getReviewQueue(kind: QueueKind): Promise<ReviewQueue> {
    return await invoke<ReviewQueue>("get_review_queue", { kind });
  }

  async getAllSettings(): Promise<AppSettings> {
    return await invoke<AppSettings>('get_all_settings');
  }

  async   getParent(currentHpo: string): Promise<string> {
     return await invoke<string>('get_hpo_parent', {current: currentHpo});
  }

}
