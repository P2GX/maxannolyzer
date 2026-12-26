
pub mod annotation;
pub mod dto;
pub mod ontology;
pub mod settings;

use annotation::maxo_annotation_container::HpoProgress;
use std::{ collections::HashMap, sync::{Arc, Mutex}};
use annotation::maxolyzer::{Maxolyzer};

use ontolius::ontology::MetadataAware;
use ontology::ontology_loader;
use tauri::{Emitter, Manager, Runtime, Window, WindowEvent};
use tauri::menu::{Menu, MenuItem, MenuItemKind};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri::State;
use tauri_plugin_fs::{init};
use tauri::AppHandle;

use crate::{annotation::maxo_annotation::MaxoAnnotation, dto::status::StatusDto};
use crate::dto::qc_entry::QcReportEntry;
use crate::annotation::analysis::Analysis;
use crate::annotation::coverage::{MaxoContext, MaxoCoverage};
use crate::annotation::ontology_update::UpdateReport;
use crate::annotation::review::{QueueKind, ReviewQueue};



#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(init()) // your custom plugin?
        .manage(Arc::new(Mutex::new(Maxolyzer::new())))
        .menu(app_menu)
        .on_menu_event(|app, event| {
            if event.id() == "quit" {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.close();
                }
            }
        })
        .on_window_event(confirm_close)
        .invoke_handler(tauri::generate_handler![
            apply_ontology_updates,
            check_ontology_updates,
            delete_annotations_of_term,
            do_annotation_qc,
            get_all_settings,
            get_annots_for_hpo,
            get_annots_for_maxo,
            get_hpo_autocomplete_terms,
            get_hpo_parent,
            get_maxo_autocomplete_terms,
            get_maxo_descendants,
            get_maxo_parents,
            replace_maxo_term,
            get_next_unannotated_hpo,
            get_skipped_terms,
            get_hpo_progress,
            delete_annotation,
            get_analysis,
            get_review_queue,
            get_maxo_coverage,
            get_maxo_context,
            get_status_dto,
            save_figure,
            has_unsaved_changes,
            load_hpo,
            load_maxo,
            load_annots,
            save_annotations,
            save_biocurator_orcid,
            omit_hpo,
            submit_maxo_annotation,
            update_descriptive_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Default menu, but on macOS Cmd+Q closes the window so the check below runs
fn app_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let menu = Menu::default(app)?;
    #[cfg(target_os = "macos")]
    if let Some(MenuItemKind::Submenu(first)) = menu.items()?.first() {
        let n_items = first.items()?.len();
        first.remove_at(n_items - 1)?; // the built-in Quit item
        first.append(&MenuItem::with_id(app, "quit", "Quit MaxoDx Curator", true, Some("Cmd+Q"))?)?;
    }
    Ok(menu)
}

/// Ask before closing if there are unsaved changes
fn confirm_close<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else { return };
    let state = window.state::<Arc<Mutex<Maxolyzer>>>();
    if !state.lock().unwrap().has_unsaved_changes() {
        return;
    }
    api.prevent_close();
    let target = window.clone();
    window
        .dialog()
        .message("You have unsaved changes. Quit anyway?")
        .title("Unsaved work")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom("Quit".into(), "Cancel".into()))
        .show(move |quit| {
            if quit {
                let _ = target.destroy();
            }
        });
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
                match ontology_loader::load_hpo_file(file.clone()) {
                    Ok(ontology) => {
                        let hpo_arc = Arc::new(ontology);
                        let mut guard = maxolyzer_arc.lock().unwrap();
                        let hpo_v = hpo_arc.version().to_string();
                        guard.set_hpo(hpo_arc);
                        let _ = guard.set_hp_json_path(file);
                        let _ = app.emit("loadedHPO", hpo_v);
                    },
                    Err(e) => {
                        let _ = app.emit("loadedHPO", format!("error: {e}"));
                    }
                }
            },
            None => {
                let _ = app.emit("loadedHPO", "cancelled");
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

                match ontology_loader::load_maxo_file(file.clone()) {
                    Ok(ontology) => {
                        let maxo_arc = Arc::new(ontology);
                        let maxo_v = maxo_arc.version().to_string();

                        let mut guard = maxolyzer_arc.lock().unwrap();
                        guard.set_maxo(maxo_arc);
                        let _ = guard.set_maxo_json_path(file);
                        let _ = window.emit("loadedMAxO", maxo_v);
                    },
                    Err(e) => {
                        let _ = window.emit("loadedMAxO", format!("error: {e}"));
                    },
                }
            },
            None => {
                let _ = window.emit("loadedMAxO", "cancelled");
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
                // the lock is released at the end of this line, before we emit
                let result = maxolyzer_arc.lock().unwrap().load_annots(file);
                let status = match result {
                    Ok(()) => "success".to_string(),
                    Err(e) => format!("error: {e}"),
                };
                let _ = app.emit("loadedAnnots", status);
            }
            None => {
                let _ = app.emit("loadedAnnots", "cancelled");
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
        let mut maxolyzer_guard = maxolyzer_arc.lock().unwrap();
        let n_new_annots = maxolyzer_guard.save_annotations()?;
        let _ = app.emit("added_term", format!("Saved {n_new_annots} new annotations."));
        Ok(())
}

#[tauri::command]
async fn check_ontology_updates(singleton: State<'_, Arc<Mutex<Maxolyzer>>>) -> Result<UpdateReport, String> {
    singleton.lock().unwrap().check_ontology_updates()
}

#[tauri::command]
async fn apply_ontology_updates(singleton: State<'_, Arc<Mutex<Maxolyzer>>>) -> Result<usize, String> {
    singleton.lock().unwrap().apply_ontology_updates()
}

#[tauri::command]
fn delete_annotations_of_term(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    term_id: String,
) -> Result<usize, String> {
    singleton.lock().unwrap().delete_annotations_of_term(&term_id)
}



#[tauri::command]
fn omit_hpo<R: Runtime>(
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
fn get_analysis(singleton: State<'_, Arc<Mutex<Maxolyzer>>>) -> Result<Analysis, String> {
    singleton.lock().unwrap().analyze_annotations()
}

#[tauri::command]
fn get_maxo_coverage(singleton: State<'_, Arc<Mutex<Maxolyzer>>>) -> Result<Vec<MaxoCoverage>, String> {
    singleton.lock().unwrap().maxo_coverage()
}

#[tauri::command]
fn get_maxo_context(singleton: State<'_, Arc<Mutex<Maxolyzer>>>, maxo_id: String) -> Result<MaxoContext, String> {
    singleton.lock().unwrap().maxo_context(&maxo_id)
}

#[tauri::command]
fn get_review_queue(singleton: State<'_, Arc<Mutex<Maxolyzer>>>, kind: QueueKind) -> Result<ReviewQueue, String> {
    singleton.lock().unwrap().review_queue(kind)
}

/// Write an exported chart to the file chosen in the save dialog
#[tauri::command]
fn save_figure(path: String, data: Vec<u8>) -> Result<(), String> {
    let is_figure = std::path::Path::new(&path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("pdf"));
    if !is_figure {
        return Err("The file name must end in .png or .pdf".to_string());
    }
    std::fs::write(&path, data).map_err(|e| format!("Could not write {path}: {e}"))
}

#[tauri::command]
fn get_maxo_descendants(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    maxo_id: String,
) -> Result<Vec<String>, String> {
    singleton.lock().unwrap().get_maxo_descendants(&maxo_id)
}

#[tauri::command]
fn get_maxo_parents(singleton: State<'_, Arc<Mutex<Maxolyzer>>>, maxo_id: String) -> Result<Vec<String>, String> {
    singleton.lock().unwrap().get_maxo_parents(&maxo_id)
}

#[tauri::command]
fn replace_maxo_term(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    annotation: MaxoAnnotation,
    new_maxo: String,
    include_descendants: bool,
) -> Result<usize, String> {
    singleton.lock().unwrap().replace_maxo_term(&annotation, new_maxo, include_descendants)
}

#[tauri::command]
fn get_hpo_progress(singleton: State<'_, Arc<Mutex<Maxolyzer>>>) -> Option<HpoProgress> {
    singleton.lock().unwrap().get_hpo_progress()
}

#[tauri::command]
fn get_skipped_terms(singleton: State<'_, Arc<Mutex<Maxolyzer>>>) -> Vec<String> {
    singleton.lock().unwrap().get_skipped_terms()
}

#[tauri::command]
fn delete_annotation(
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
    annotation: MaxoAnnotation,
) -> Result<(), String> {
    singleton.lock().unwrap().delete_annotation(&annotation)
}

/// Lets the pages show whether there is anything to save
#[tauri::command]
fn has_unsaved_changes(singleton: State<'_, Arc<Mutex<Maxolyzer>>>) -> bool {
    singleton.lock().unwrap().has_unsaved_changes()
}

#[tauri::command]
fn get_status_dto(singleton: State<'_, Arc<Mutex<Maxolyzer>>>)
-> Result<StatusDto, String> {
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
    let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
    maxolyzer_guard.get_status_dto()
}

#[tauri::command]
fn get_hpo_parent(singleton: State<'_, Arc<Mutex<Maxolyzer>>>, current: String)
-> Result<String, String> {
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
    let maxolyzer_guard = maxolyzer_arc.lock().unwrap();
    maxolyzer_guard.get_hpo_parent(current)
}