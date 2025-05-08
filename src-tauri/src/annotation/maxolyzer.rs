use std::{any::Any, sync::Arc};

use ontolius::{ontology::{csr::FullCsrOntology, HierarchyQueries, OntologyTerms}, term::MinimalTerm, Identified, TermId};

use super::maxo_annotation_container::MaxoAnnotationContainer;



#[derive(Default)]
pub struct Maxolyzer {
    hpo: Option<Arc<FullCsrOntology>>,
    maxo: Option<Arc<FullCsrOntology>>,
    annotationContainer: Option<MaxoAnnotationContainer>,
    hpo_auto_complete: Vec<String>,
    max_auto_complete: Vec<String>,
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
        println!("SET MAxO");
    }

    pub fn set_annotations(&mut self, annots: &Vec<String>) {

    }

    fn initialize_hpo_autocomplete(&mut self) {
        let phenotypic_abnormality: TermId = "HP:0000118".parse().unwrap();
        let mut i = 0;
        match &self.hpo {
            Some(hpo) => {
                self.hpo_auto_complete.clear();
                for tid in hpo.iter_term_ids() {
                    match hpo.term_by_id(tid) {
                        Some(term) => {
                            if hpo.is_descendant_of(tid, &phenotypic_abnormality) {
                                let label = term.name();
                                let ac_string = format!("{tid} - {label}");
                                println!("{} {}\n", i, &ac_string);
                                i += 1;
                              //  self.hpo_auto_complete.push(ac_string);
                            }
                        },
                        None => { eprintln!("Could not retrieve term for {}", tid); }
                    }
                   
                }
                println!("Initialized HPO autocomplete with {} terms from Phenotypic abnormality", self.hpo_auto_complete.len());
            },
            None => { eprintln!("Could not init HPO - should never happen")},
        }
    }

    pub fn get_hpo_autocomplete(&self) -> &Vec<String> {
        &self.hpo_auto_complete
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