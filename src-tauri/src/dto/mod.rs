use serde::Serialize;

pub mod qc_entry;
pub mod status;
pub mod term_dto;


#[derive(Clone,Serialize)]
pub struct SettingsDto {
    hpo_version: String,
    hpo_n_terms: usize,
    maxo_version: String,
    max_n_terms: usize,
    maxo_n_diagnostic_terms: usize,
    n_annotations: usize
}

impl SettingsDto  {
    pub fn new( hpo_version: String,
        hpo_n_terms: usize,
        maxo_version: String,
        max_n_terms: usize,
        maxo_n_diagnostic_terms: usize,
        n_annotations: usize) -> Self {
            Self { hpo_version, 
                hpo_n_terms, 
                maxo_version, 
                max_n_terms, 
                maxo_n_diagnostic_terms, 
                n_annotations
            }
        }
}