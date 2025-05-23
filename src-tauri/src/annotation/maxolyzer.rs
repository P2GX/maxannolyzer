use std::{any::Any, sync::Arc};

use ontolius::{common::hpo::PHENOTYPIC_ABNORMALITY, ontology::{csr::FullCsrOntology, HierarchyQueries, HierarchyWalks, OntologyTerms}, term::MinimalTerm, Identified, TermId};
use serde::Serialize;

use super::maxo_annotation_container::MaxoAnnotationContainer;



#[derive(Default)]
pub struct Maxolyzer {
    hpo: Option<Arc<FullCsrOntology>>,
    maxo: Option<Arc<FullCsrOntology>>,
    annotation_container: Option<MaxoAnnotationContainer>,
    hpo_auto_complete: Vec<String>,
    maxo_auto_complete: Vec<String>,
    annotation_auto_complete: Vec<String>
}


impl Maxolyzer {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn set_hpo(&mut self, hpo: Arc<FullCsrOntology>) {
        self.hpo = Some(hpo);
        self.initialize_hpo_autocomplete();
        println!("SET HPO");
    }

    pub fn set_maxo(&mut self, maxo: Arc<FullCsrOntology>) {
        self.maxo = Some(maxo);
        self.initialize_maxo_autocomplete();
        println!("SET MAxO");
    }

    pub fn set_annotations(&mut self, annots: &Vec<String>) {

    }

    fn initialize_hpo_autocomplete(&mut self) {
        // let phenotypic_abnormality: TermId = "HP:0000118".parse().unwrap();
        match &self.hpo {
            Some(hpo) => {
               
                self.hpo_auto_complete.clear();
                for tid in  hpo.iter_descendant_ids(&PHENOTYPIC_ABNORMALITY) {
                    match hpo.term_by_id(tid) {
                        Some(term) => {
                            let label = term.name();
                            let ac_string = format!("{tid} - {label}");
                            self.hpo_auto_complete.push(ac_string);
                            
                        },
                        None => { eprintln!("Could not retrieve term for {}", tid); }
                    }
                   
                }
                println!("Initialized HPO autocomplete with {} terms from Phenotypic abnormality", self.hpo_auto_complete.len());
            },
            None => { eprintln!("Could not init HPO - should never happen")},
        }
    }

    fn initialize_maxo_autocomplete(&mut self) {
        let diagnostic_procedure: TermId = "MAXO:0000003".parse().unwrap();
        match &self.maxo {
            Some(maxo) => {
                self.maxo_auto_complete.clear();
                for tid in  maxo.iter_descendant_ids(&diagnostic_procedure) {
                    match maxo.term_by_id(tid) {
                        Some(term) => {
                            let label = term.name();
                            let ac_string = format!("{tid} - {label}");
                            self.maxo_auto_complete.push(ac_string);
                            
                        },
                        None => { eprintln!("Could not retrieve term for {}", tid); }
                    }
                }
                println!("Initialized MAxO autocomplete with {} terms from diagnostic procedure", self.maxo_auto_complete.len());
            },
            None => { eprintln!("Could not init MAxO - should never happen")},
        }
    }

    pub fn get_hpo_autocomplete(&self) -> &Vec<String> {
        &self.hpo_auto_complete
    }
    pub fn get_maxo_autocomplete(&self) -> &Vec<String> {
        &self.maxo_auto_complete
    }

    pub fn hpo_version(&self) -> String {
        "waiting for ontolius update".to_string()
    }

    pub fn hpo_n_terms(&self) -> usize {
        match &self.hpo {
            Some(hpo) => hpo.len(),
            None => 0
        }
    }

    pub fn maxo_version(&self) -> String {
        "waiting for ontolius update".to_string()
    }

    pub fn maxo_n_terms(&self) -> usize {
        match &self.maxo {
            Some(maxo) => maxo.len(),
            None => 0
        }
    }

    pub fn maxo_n_diagnostic_terms(&self) -> usize {
        42
    }

    pub fn n_annotations(&self) -> usize {
        42
    }
    
}


use tauri::{AppHandle, Emitter};
use crate::dto::SettingsDto; 
use std::sync::Mutex;

pub fn emit_settings_data_internal(
    app: &AppHandle,
    state: &Arc<Mutex<Maxolyzer>>,
) -> Result<(), String> {
    let maxolyzer = state.lock().unwrap();

    let dto = SettingsDto::new(
        maxolyzer.hpo_version(), 
        maxolyzer.hpo_n_terms(),
        maxolyzer.maxo_version(),
        maxolyzer.maxo_n_terms(),
        maxolyzer.maxo_n_diagnostic_terms(),
        maxolyzer.n_annotations()
    );

    app.emit("settings-data", dto)
        .map_err(|e| format!("Failed to emit settings-data: {}", e))
}

/* Tauri command wrapper
#[tauri::command]
pub async fn emit_settings_data(
    app: AppHandle,
    state: tauri::State<'_, Mutex<Arc<Maxolyzer>>>,
) -> Result<(), String> {
    let inner_arc = {
        let lock = state.lock().unwrap(); 
        lock.clone() 
    };
    let wrapped = Arc::new(Mutex::new(inner_arc));
    emit_settings_data_internal(&app, &wrapped)
}*/