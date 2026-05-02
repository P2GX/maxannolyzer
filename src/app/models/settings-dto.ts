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

export interface StatusDto {
  hpoLoaded: boolean;
  hpoJsonPath: string | null;
  hpoVersion: string | null;
  nHpoTerms: number;
  maxoLoaded: boolean;
  maxoJsonPath: string | null;
  maxoVersion: string | null;
  nMaxoTerms: number;
  annotsLoaded: boolean;
  nAnnots: number;
  annotsPath: string | null;
  biocuratorOrcid: string | null;
}




export function defaultStatusDto(): StatusDto {
    return {
      hpoLoaded: false,
      hpoJsonPath: null,
      hpoVersion: null,
      nHpoTerms: 0,
      maxoLoaded: false,
      maxoJsonPath: null,
      maxoVersion: null,
      nMaxoTerms: 0,
      annotsLoaded: false,
      nAnnots : 0,
      annotsPath: null,
      biocuratorOrcid: null
    };
}