import { Injectable } from '@angular/core';
import { invoke } from "@tauri-apps/api/core";
import { MaxoAnnotation } from '../models/model';

@Injectable({
  providedIn: 'root'
})
export class ConfigService {
 
  constructor() {}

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

  async updateAnnotationStats(): Promise<Record<string, string>> {
    console.log("Calling update ano stas")
    return await invoke<Record<string, string>>('update_descriptive_stats');
  }

  async getNextUnannotatedHpo(): Promise<String> {
    return await invoke<string>("get_next_unannotated_hpo");
  }

  async submitAnnotation(hpoString: string, maxoString: string, relation: string, includeDescendants: boolean): Promise<void> {
    console.log("submitAnnotation: ", hpoString, maxoString, relation, includeDescendants);
    try {
      const result = await invoke<string>("submit_maxo_annotation", {
        hpoString,
        maxoString,
        relation,
        includeDescendants
      });
      console.log('Annotation submitted:', result);
    } catch (error) {
      console.error('Error submitting annotation:', error);
    }
  }

  async set_not_annotated_hpo(hpoString: string): Promise<void> {
    console.log("Skipping (cannot annotate):", hpoString);
    try {
      const result = await invoke<string>("set_not_annotated_hpo", {
        hpoString,
      });
      console.log("Successfully set not-annotated");
    } catch (error) {
      console.error('Error submitting annotation:', error);
    }
  }


  async doQc(): Promise<String> {
    return await invoke<String>("do_annotation_qc");
  }

  async cleanupQc() {
    return await invoke<String>("cleanup_qc");
  }

  async saveAnnotations(): Promise<void> {
    return await invoke<void>("save_annotations");
  }

  async getAnnotsForHpo(tid: string): Promise<MaxoAnnotation[]> {
    return await invoke<MaxoAnnotation[]>("get_annots_for_hpo", {tid: tid});
  }


}
