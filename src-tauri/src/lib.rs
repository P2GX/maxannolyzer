
pub mod annotation;
pub mod dto;
pub mod ontology;

use std::{os::macos::raw::stat, result, sync::{Arc, Mutex}};
use annotation::maxolyzer::{emit_settings_data_internal, Maxolyzer};
use ontolius::ontology::csr::FullCsrOntology;
use ontolius::io::OntologyLoaderBuilder;
use ontology::ontology_loader;
use tauri::{menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder}, Emitter, Manager, Runtime};
use tauri::State;
use tauri_plugin_fs::{init, FilePath};
use tauri_plugin_dialog::DialogExt;
use tauri::AppHandle;




#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(init()) // your custom plugin?
        .manage(Arc::new(Mutex::new(Maxolyzer::new())))
        .invoke_handler(tauri::generate_handler![
            load_hpo,
            load_maxo,
            load_annots,
            get_hpo_autocomplete_terms,
            get_maxo_autocomplete_terms,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}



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
                match ontology_loader::load_ontology(file) {
                    Ok(ontology) => {
                        let hpo_arc = Arc::new(ontology);
                        let mut guard = maxolyzer_arc.lock().unwrap(); // Lock INSIDE the thread
                        guard.set_hpo(hpo_arc);
                        let _ = app.emit("loadedHPO", "success");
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



#[tauri::command]
async fn load_maxo(
    app: AppHandle,
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
) -> Result<(), String> {
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
    std::thread::spawn(move || {
        match app.dialog().file().blocking_pick_file() {
            Some(file) => {
                app.emit("loadedMAxO", "loading").unwrap();  
                match ontology_loader::load_ontology(file) {
                    Ok(ontology) => {
                        let maxo_arc = Arc::new(ontology);
                        let mut guard = maxolyzer_arc.lock().unwrap(); // Lock INSIDE the thread
                        guard.set_maxo(maxo_arc);
                        app.emit("loadedMAxO", "success").unwrap();  
                    },
                    Err(_) => { app.emit("loadedMAxO", "failure").unwrap(); },
                }
                
            },
            None => {
                app.emit("loadedMAxO", "failure").unwrap();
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
    let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
    std::thread::spawn(move || {
        match app.dialog().file().blocking_pick_file() {
            Some(file) => {
                app.emit("loadedAnnots", "loading").unwrap();  
               
                //maxolyzer.set_hpo(hpo_arc);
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
async fn save_annotations(
    app: AppHandle,  
    singleton: State<'_, Arc<Mutex<Maxolyzer>>>,
) -> Result<(), String> {
     let maxolyzer_arc: Arc<Mutex<Maxolyzer>> = Arc::clone(&*singleton); // dereference and clone
    let contents = "fake".to_string();
    std::thread::spawn(move || {
        let result = app.dialog().file().blocking_save_file();
        if result.is_none() {
            return;
        }
        let file_path = result.unwrap();
        match file_path.as_path() {
            Some(path) =>  {
                std::fs::write(path, contents).expect("Failed to write to file");
            },
            None => {
                let _ = app.emit("annots_saved", "failure");
            }
        }
       
        let _ = app.emit("annots_saved", "OK");
    });
    
  Ok(())
}

#[tauri::command]
async fn open_settings_window<R: Runtime>(app: tauri::AppHandle<R>) -> Result<(), String> {
    std::thread::spawn(move || {
        let opt = app.get_webview_window("settings_window");
        if let Some(window) = opt {
            window.set_focus();
        } else {
            tauri::WebviewWindowBuilder::new(
                &app,
                "settings_window",
                tauri::WebviewUrl::App("/settings".into())
            )
            .title("Settings")
            .build()
            .unwrap();
        }
    });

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
        println!("query: {}", query);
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
        println!("query: {}", query);
        terms
            .into_iter()
            .filter(|t| t.to_lowercase().contains(&query.to_lowercase()))
            .cloned()
            .collect()
}

fn emit_status<R: Runtime>(app: &AppHandle<R>, topic: &str, status: &str) {
    let _ = app.emit(topic, status);
}
