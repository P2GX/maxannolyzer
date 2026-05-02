use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusDto {
    pub hpo_loaded: bool,
    pub hpo_json_path: Option<String>,
    pub hpo_version: Option<String>,
    pub n_hpo_terms: usize,
    pub maxo_loaded: bool,
    pub maxo_json_path: Option<String>,
    pub maxo_version: Option<String>,
    pub n_maxo_terms: usize,
    pub annots_loaded: bool,
    pub n_annots: usize,
    pub annots_path: Option<String>,
    pub biocurator_orcid: Option<String>,
}