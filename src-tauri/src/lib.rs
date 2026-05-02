
pub mod annotation;
pub mod dto;
pub mod ontology;
pub mod settings;

use std::{ collections::HashMap, sync::{Arc, Mutex}};
use annotation::maxolyzer::{Maxolyzer};

use ontolius::ontology::MetadataAware;
use ontology::ontology_loader;
use tauri::{Emitter, Manager, Runtime};
use tauri::State;
use tauri_plugin_fs::{init};
use tauri_plugin_dialog::DialogExt;
use tauri::AppHandle;

use crate::{annotation::maxo_annotation::MaxoAnnotation, dto::status::StatusDto};
use crate::dto::qc_entry::QcReportEntry;



#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(init()) // your custom plugin?
        .manage(Arc::new(Mutex::new(Maxolyzer::new())))
        .invoke_handler(tauri::generate_handler![
            cleanup_qc,
            do_annotation_qc,
            get_all_settings,
            get_annots_for_hpo,
            get_annots_for_maxo,
            get_hpo_autocomplete_terms,
            get_maxo_autocomplete_terms,
            get_next_unannotated_hpo,
            get_status_dto,
            load_hpo,
            load_maxo,
            load_annots,
            save_annotations,
            save_biocurator_orcid,
            set_not_annotated_hpo,
            submit_maxo_annotation,
            update_descriptive_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}


/// Load the HPO from hp.json
#[tauri::command]
async fn load_hpo(
    app: AppHandle,
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
) -> Result<(), String> {
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
    std::thread::spawn(move || {
        match app.dialog().file().blocking_pick_file() {
            Some(file) => {
                let _ = app.emit("loadedHPO", "loading");
                match ontology_loader::load_ontology(file.clone()) {
                    Ok(ontology) => {
                        let hpo_arc = Arc::new(ontology);
                        let mut guard = maxolyzer_arc.lock().unwrap(); 
                        let hpo_v = hpo_arc.version().to_string();
                        guard.set_hpo(hpo_arc);
                        let _ = guard.set_hp_json_path(file);
                        let _ = app.emit("loadedHPO", hpo_v);
                    },
                    Err(_) => {
                        let _ = app.emit("loadedHPO", "failure");
                    }
                }
            },
            None => {
                let _ = app.emit("loadedHPO", "failure");
            }
        }
    });
    Ok(())
}


/// Load MAxO from maxo.json
#[tauri::command]
async fn load_maxo(
    app: AppHandle,
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
) -> Result<(), String> {
    let maxolyzer_arc = Arc::clone(&*singleton);
    
    // Grab the window handle before moving into the thread
    let window = app.get_webview_window("main").ok_or("Main window not found")?;

    std::thread::spawn(move || {
        match app.dialog().file().blocking_pick_file() {
            Some(file) => {
                // Use the window handle to emit
                let _ = window.emit("loadedMAxO", "loading"); 
                
                match ontology_loader::load_ontology(file.clone()) {
                    Ok(ontology) => {
                        let maxo_arc = Arc::new(ontology);
                        let maxo_v = maxo_arc.version().to_string();
                        
                        let mut guard = maxolyzer_arc.lock().unwrap(); 
                        guard.set_maxo(maxo_arc);
                        let _ = guard.set_maxo_json_path(file);
                        let _ = window.emit("loadedMAxO", maxo_v);
                    },
                    Err(_) => { 
                        let _ = window.emit("loadedMAxO", "failure"); 
                    },
                }
            },
            None => {
                let _ = window.emit("loadedMAxO", "failure");
            }
        };
    });
    Ok(())
}


#[tauri::command]
async fn load_annots(
    app: AppHandle,
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
) -> Result<(), String> {
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); 
    std::thread::spawn(move || {
        match app.dialog().file().blocking_pick_file() {
            Some(file) => {
                let mut maxolyzer = maxolyzer_arc.lock().unwrap(); 
                let result = maxolyzer.load_annots(file.clone()).map_err(|e| e.to_string());
                let _ = maxolyzer.set_annotation_path(file);
                if result.is_err() {
                    app.emit("loadedAnnots", "failure").unwrap();
                }
                app.emit("loadedAnnots", "success").unwrap();  
            },
            None => {
                app.emit("loadedAnnots", "failure").unwrap();
            }
        };
    });

    Ok(())
}





#[tauri::command]
async fn get_all_settings(singleton: State<'_, Arc<Mutex<Maxolyzer>>>) 
    -> Result<HashMap<String, String>, String> {
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
    let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
    Ok(maxolyzer_guard.get_all_settings()?)
}

#[tauri::command]
async fn save_biocurator_orcid(singleton: State<'_, Arc<Mutex<Maxolyzer>>>, orcid: String) 
    -> Result<(), String> {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let mut maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        maxolyzer_guard.save_biocurator_orcid(orcid)?;

        Ok(())
}


/// This function supplies the autocompletion candidates for angular for the HPO
/// The JavaScript ensures that query is at least 3 letters
#[tauri::command]
fn get_hpo_autocomplete_terms(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    query: String) -> Vec<String> {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        let terms = maxolyzer_guard.get_hpo_autocomplete();
        println!("get_hpo_autocomplete_terms {}", query);
        terms
            .into_iter()
            .filter(|t| t.to_lowercase().contains(&query.to_lowercase()))
            .cloned()
            .collect()
}

/// This function supplies the autocompletion candidates for angular for the HPO
/// The JavaScript ensures that query is at least 3 letters
#[tauri::command]
fn get_maxo_autocomplete_terms(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    query: String) -> Vec<String> {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        let terms = maxolyzer_guard.get_maxo_autocomplete();
        terms
            .into_iter()
            .filter(|t| t.to_lowercase().contains(&query.to_lowercase()))
            .cloned()
            .collect()
}



#[tauri::command]
fn update_descriptive_stats<R: Runtime>(
    app: tauri::AppHandle<R>,  
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>)  {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        let descriptive_map: Vec<Vec<String>> = maxolyzer_guard.annotation_stats();
        println!("stats {:?}", descriptive_map);
        let _ = app.emit("updateTable", descriptive_map);
}


#[tauri::command]
fn get_next_unannotated_hpo(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>) -> Result<String,String> {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        let next_hpo = maxolyzer_guard.get_next_unannotated_hpo()?;
        Ok(next_hpo)
}


#[tauri::command]
fn submit_maxo_annotation<R: Runtime>(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    app: tauri::AppHandle<R>, 
    hpo_string: String,
    maxo_string: String,
    relation: String,
    include_descendants: bool
) -> Result<String,String> {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let mut maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        let n_added = maxolyzer_guard.submit_maxo_annotation(hpo_string.clone(), maxo_string.clone(), relation.clone(), include_descendants)?;
        let added = n_added.0;
        let tried = n_added.1;
        if added > 1 {
            let _ = app.emit("annotAdded", format!("{hpo_string}:{relation}:{maxo_string} (added {added}/{tried} descendants)"));
        } else {
            let _ = app.emit("annotAdded", format!("{hpo_string}:{relation}:{maxo_string}"));
        }
        let _ = app.emit("clear_gui", "descendants");
       // Extract the ID (assuming format "HP:0001234 - Label") or just return the string
        let hpo_id = hpo_string.split(" - ").next().unwrap_or(&hpo_string).to_string();
        
        Ok(hpo_id) // Return the ID to the frontend
}


#[tauri::command]
fn do_annotation_qc(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
) -> Result<Vec<QcReportEntry>, String> {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        let qc_entries = maxolyzer_guard.do_annotation_qc();
       Ok(qc_entries)
}



#[tauri::command]
fn get_annots_for_hpo(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    tid: String
) -> Result<Vec<MaxoAnnotation>, String> {
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); 
    let maxolyzer = maxolyzer_arc.lock().unwrap();
    let annots = maxolyzer.get_annots_for_hpo(&tid);
    Ok(annots)
}

#[tauri::command]
fn get_annots_for_maxo(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    tid: String
) -> Result<Vec<MaxoAnnotation>, String> {
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); 
    let maxolyzer = maxolyzer_arc.lock().unwrap();
    let annots = maxolyzer.get_annots_for_maxo(&tid);
    Ok(annots)
}




#[tauri::command]
fn save_annotations<R: Runtime>(
    app: tauri::AppHandle<R>, 
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
) -> Result<(), String> {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        let n_new_annots = maxolyzer_guard.save_annotations()?;
        let _ = app.emit("added_term", format!("Saved {n_new_annots} new annotations."));

        Ok(())
}

#[tauri::command]
fn cleanup_qc(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
) -> Result<Vec<QcReportEntry>, String> {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let mut maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        let qc_entries = maxolyzer_guard.cleanup_qc();
        /* 
        if let Some(window) = option {
            let _ = window.set_focus();
        } else {
            WebviewWindowBuilder::new(
                &app,
                "qc_window",
                WebviewUrl::External(url)
            )
            .build()
            .unwrap();
        }*/
        Ok(qc_entries)
}




#[tauri::command]
fn set_not_annotated_hpo<R: Runtime>(
    app: tauri::AppHandle<R>, 
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    hpo_string: String,
)  {
        let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
        let mut maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        maxolyzer_guard.set_not_annotated(hpo_string);
        let _ = app.emit("clear_gui", "hpo&maxo");
}

#[tauri::command]
fn get_status_dto(singleton: State<'_, Arc<Mutex<Maxolyzer>>>)
-> Result<StatusDto, String> {
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
    let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
    maxolyzer_guard.get_status_dto()
}