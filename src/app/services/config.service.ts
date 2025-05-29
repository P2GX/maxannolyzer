import { Injectable } from '@angular/core';
import { invoke } from "@tauri-apps/api/core";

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

  async selectPhetoolsTemplatePath(): Promise<string|string> {
    return await invoke<string|string>("select_phetools_template_path");
  }

  async getPhetoolsMatrix(): Promise<string[][]> {
    return await invoke<string[][]>("get_phetools_table");
  }

  async loadExistingPhetoolsTemplate(ptTemplatePath: string): Promise<void> {
    //return await invoke();
  }

  async hpoInitialized(): Promise<boolean > {
    return await invoke<boolean>("hpo_initialized");
  }

  async checkReadiness(): Promise<boolean > {
    return await invoke<boolean>("check_if_phetools_is_ready");
  }

  async updateAnnotationStats(): Promise<Record<string, string>> {
    return await invoke<Record<string, string>>('update_descriptive_stats');
  }

  async getNextUnannotatedHpo(): Promise<String> {
    return await invoke<string>("get_next_unannotated_hpo");
  }

  async submitAnnotation(hpoString: string, maxoString: string, relation: string): Promise<void> {
    console.log("submitAnnotation: ", hpoString, maxoString, relation);
    try {
      const result = await invoke<string>("submit_maxo_annotation", {
        hpoString,
        maxoString,
        relation
      });
      console.log('Annotation submitted:', result);
    } catch (error) {
      console.error('Error submitting annotation:', error);
    }
  }


}
