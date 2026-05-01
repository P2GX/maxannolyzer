export interface SettingsDto {
    hpo_version: string;
    hpo_n_terms: number;
    maxo_version: string;
    max_n_terms: number;
    maxo_n_diagnostic_terms: number;
    n_annotations: number;
  }

export type AppSettings = Record<string, string>;


export interface QcReportEntry {
  item: string;    
  message: string; 
  isError: boolean; 
}