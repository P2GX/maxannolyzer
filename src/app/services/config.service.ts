import {  inject, Injectable, signal } from '@angular/core';
import { invoke } from "@tauri-apps/api/core";
import { MaxoAnnotation } from '../models/model';
import { AppSettings, QcReportEntry } from '../models/settings-dto';
import { TableRow } from '../files/files.component';
import { NotificationService } from './notification.service';


@Injectable({
  providedIn: 'root'
})
export class ConfigService {

  notificationService = inject(NotificationService);
  





  async selectHpJsonFile(): Promise<string | null> {
    return await invoke<string | null>('select_hp_json_download_path');
  }

  async loadHumanPhenotypeOntology(hpJsonPath: string): Promise<void> {
    return await invoke("load_hpo_from_hp_json", { hpoJsonPath:  hpJsonPath });
  }

  async getHpoVersion(): Promise<string | string > {
    return await invoke<string | string>("get_hpo_version");
  }

  async getHpJsonPath(): Promise<string | string> {
    return await invoke<string | string>("get_hp_json_path");
  }

  async loadMaxo(): Promise<void> {
    await invoke<void>('load_maxo');
  }

   async loadHpo(): Promise<void> {
    await invoke<void>('load_hpo');
  }

 

  async hpoInitialized(): Promise<boolean > {
    return await invoke<boolean>("hpo_initialized");
  }

  async checkReadiness(): Promise<boolean > {
    return await invoke<boolean>("check_if_phetools_is_ready");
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

  async cleanupQc(): Promise<QcReportEntry[]>{
    return await invoke<QcReportEntry[]>("cleanup_qc");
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


  async getAllSettings(): Promise<AppSettings> {
    return await invoke<AppSettings>('get_all_settings');
  }

  async   getParent(currentHpo: string): Promise<string> {
     return await invoke<string>('get_hpo_parent', {current: currentHpo});
  }


}
