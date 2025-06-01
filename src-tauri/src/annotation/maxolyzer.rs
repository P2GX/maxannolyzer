use std::{collections::HashMap, str::FromStr, sync::Arc};

use ontolius::{common::hpo::PHENOTYPIC_ABNORMALITY, ontology::{csr::FullCsrOntology, HierarchyWalks, OntologyTerms}, term::MinimalTerm, TermId};
use tauri_plugin_fs::FilePath;

use super::{annotation_qc::AnnotationQc, maxo_annotation_container::MaxoAnnotationContainer, maxo_relation::MaxoRelation};



#[derive(Default)]
pub struct Maxolyzer {
    hpo: Option<Arc<FullCsrOntology>>,
    maxo: Option<Arc<FullCsrOntology>>,
    annotation_container: Option<MaxoAnnotationContainer>,
    hpo_auto_complete: Vec<String>,
    maxo_auto_complete: Vec<String>,
    /// Number of annotations at start of session or at the last save operation
    n_existing_annots: usize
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
    }

    pub fn set_maxo(&mut self, maxo: Arc<FullCsrOntology>) {
        self.maxo = Some(maxo);
        self.initialize_maxo_autocomplete();
    }

    pub fn load_annots(&mut self, file: FilePath ) -> Result<(), String> {
        let path = file.as_path().ok_or("No file selected")?;
        let maxo_annot_cont = MaxoAnnotationContainer::init_from_path(path)?;
        self.n_existing_annots = maxo_annot_cont.annotation_count();
        self.annotation_container = Some(maxo_annot_cont);
        Ok(())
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
                            println!("{}", ac_string);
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

    pub fn n_annotated_hpo_terms(&self) -> usize {
        match &self.annotation_container {
            Some(container) => container.annotated_hpo_count(),
            None => 0 as usize
        }
    }

    pub fn n_maxo_annotations(&self) -> usize {
        match &self.annotation_container {
            Some(container) => container.annotation_count(),
            None => 0 as usize
        }
    }

    /// return a matrix of strings for display in the table on the front end
    pub fn annotation_stats(&self) -> Vec<Vec<String>> {
        let mut rows: Vec<Vec<String>> = Vec::new();
        let n_hpo = self.hpo_n_terms();
        rows.push(vec!["HPO terms".to_string(), format!("{n_hpo}")]);
        let n_maxo_annots = self.n_maxo_annotations();
        rows.push(vec!["Diagnostic MAxO/HPO annotations".to_string(), format!("{n_maxo_annots}")]);
        let n_hpo_ann = self.n_annotated_hpo_terms();
        rows.push(vec!["Annotated HPOs".to_string(), format!("{n_hpo_ann}")]);
        let n_maxo = self.maxo_n_terms();
        rows.push(vec!["MAxO terms".to_string(), format!("{n_maxo}")]);
        rows
    }

    pub fn get_next_unannotated_hpo(&self) -> Result<String, String> {
        match &self.annotation_container {
            Some(container) => {
                match &self.hpo {
                    Some(hpo) => {
                        let hpo_clone = hpo.clone();
                        return container.get_next_unannotated_hpo(hpo_clone);
                    } 
                    None => return Err(format!("HPO not initialized")),
                }
            }, 
            None => Ok("".to_string()),
        }
    }

    /// TODO get this from settings module
    pub fn get_orcid(&self) -> String {
        "ORCID:0000-0002-0736-9199".to_string()
    }

    pub fn submit_maxo_annotation(
        &mut self,
        hpo_string: String,
        maxo_string: String,
        relation: String,
        include_descendants: bool
    ) -> Result<(i32,i32), String> {
        let hpo_parts: Vec<&str> = hpo_string.splitn(2, '-').map(|s| s.trim()).collect();
        let maxo_parts: Vec<&str> = maxo_string.splitn(2, '-').map(|s| s.trim()).collect();
        let maxo_relation = MaxoRelation::from_string(&relation)?;

        if hpo_parts.len() != 2 {
            return Err(format!("Malformed HPO string: {}", hpo_string));
        }
        if maxo_parts.len() != 2 {
            return Err(format!("Malformed maxo string: {}", maxo_string));
        }
        let orcid = self.get_orcid();
        let container = match &mut self.annotation_container {
            Some(container) => container,
            None => return Err("Annotations not initialized".to_string()),
        };
        let hpo_clone = match &self.hpo {
            Some(hpo) => hpo.clone(),
            None => return Err("HPO not initialized".to_string()),
        };
        let mut hpo_dto_list: Vec<TermDto> = Vec::new();
        let hpo_id = TermId::from_str(hpo_parts[0]).map_err(|e|e.to_string())?;
        let hpo_label = hpo_parts[1];
        let maxo_id = TermId::from_str(maxo_parts[0]).map_err(|e|e.to_string())?;
        let maxo_label = maxo_parts[1];
        let maxo_dto = TermDto::new(&maxo_id, maxo_label);
        hpo_dto_list.push(TermDto::new(&hpo_id, hpo_label));
        if include_descendants {
            for tid in hpo_clone.iter_descendant_ids(&hpo_id) {
                match hpo_clone.term_by_id(tid) {
                    Some(term) => {
                        hpo_dto_list.push(TermDto::new(tid, term.name()));
                    },
                    None => return Err(format!("Could not retrieve Term for {tid}")),
                }
            }
        }
        let mut annotations_tried = 0;
        let mut annotations_added = 0;
        for hpo_dto in hpo_dto_list {
            annotations_added += container.add_annotation(&hpo_dto, &maxo_dto, maxo_relation.clone(), &orcid);
            annotations_tried += 1;
        }
        Ok((annotations_added, annotations_tried))
    }

    pub fn save_annotations(&self) -> Result<usize, String> {
        match &self.annotation_container {
            Some(container) => {
                let n_total_annots = container.annotation_count();
                let n_new_annots = n_total_annots - self.n_existing_annots;
                container.write_to_file().map_err(|e| e.to_string())?;
                Ok(n_new_annots)
            }
            None => Err(format!("Annotations not initialized")),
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

    pub fn n_annotations(&self) -> usize {
        match &self.annotation_container {
            Some(container) => {
                container.annotation_count()
            },
            None => 0,
        }
    }

    pub fn n_annotated_hpo(&self) -> usize {
        match &self.annotation_container {
            Some(container) => {
                container.annotated_hpo_count()
            },
            None => 0,
        }
    }

    pub fn do_annotation_qc(&self) -> String {
        let hpo = match &self.hpo {
            Some(hpo) => hpo,
            None => return "<h1>HPO not initialized</h1>".to_string(),
        };

        let maxo = match &self.maxo {
            Some(maxo) => maxo,
            None => return "<h1>MAXO not initialized</h1>".to_string(),
        };

        let container = match &self.annotation_container {
            Some(container) => container,
            None => return "<h1>Annotations not initialized</h1>".to_string(),
        };
        let annot_qc = AnnotationQc::new(hpo.clone(), maxo.clone());
        let html = annot_qc.do_qc(&container.get_sorted_annotations());
        return html;
    }


    pub fn cleanup_qc(&mut self) -> String {
        let hpo = match &self.hpo {
            Some(hpo) => hpo,
            None => return "<h1>HPO not initialized</h1>".to_string(),
        };

        let maxo = match &self.maxo {
            Some(maxo) => maxo,
            None => return "<h1>MAXO not initialized</h1>".to_string(),
        };

        let container = match &mut self.annotation_container {
            Some(container) => container,
            None => return "<h1>Annotations not initialized</h1>".to_string(),
        };
        let annot_qc = AnnotationQc::new(hpo.clone(), maxo.clone());
        match annot_qc.cleanup(container) {
            Ok(html) => { return html; },
            Err(e) => { return format!("<h2>Error with cleanup qc</h><p>{e}</p>"); },
        };
    }
    
}


use tauri::{AppHandle, Emitter};
use crate::dto::{term_dto::TermDto, SettingsDto}; 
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
        maxolyzer.maxo_n_terms(),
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