
pub mod annotation;
pub mod dto;
pub mod ontology;

use std::{os::macos::raw::stat, result, sync::{Arc, Mutex}};
use annotation::maxolyzer::{emit_settings_data_internal, Maxolyzer};
use ontolius::ontology::csr::FullCsrOntology;
use ontolius::io::OntologyLoaderBuilder;
use ontology::ontology_loader;
use tauri::{menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder}, Emitter, Manager, Runtime, State};
use tauri_plugin_fs::{init, FilePath};
use tauri_plugin_dialog::DialogExt;
use tauri::AppHandle;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let maxolyzer = Arc::new(Mutex::new(Maxolyzer::new()));
   

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(maxolyzer.clone())
        .setup(move |app|{
            let settings_menu_item = MenuItemBuilder::new("Show settings")
                .id("settings")
                .build(app)
                .unwrap();
            let file_sub_menu = SubmenuBuilder::new(app, "File")
                .items(&[&settings_menu_item])
                .build()
                .unwrap();
            let menu = MenuBuilder::new(app)
                .items(&[&file_sub_menu])
                .build()
                .unwrap();

            let maxolyzer_for_menu = maxolyzer.clone();

            app.on_menu_event(move |app, event| {
                if event.id == settings_menu_item.id() {
                    let maxolyzer = maxolyzer_for_menu.lock().unwrap();
                    let _ = emit_settings_data_internal(app, &maxolyzer_for_menu);
                }
            });
            app.set_menu(menu).unwrap();


            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(init())
        .invoke_handler(tauri::generate_handler![
            load_hpo,
            load_maxo,
            load_annots,
            get_hpo_autocomplete_terms,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}



#[tauri::command]
async fn load_hpo(
    app: AppHandle,
    state: State<'_, Arc<Mutex<Maxolyzer>>>
) -> Result<(), String> {
    let maxolyzer_arc = Arc::clone(&state);
    std::thread::spawn(move || {
        match app.dialog().file().blocking_pick_file() {
            Some(file) => {
                app.emit("loadedHPO", "loading").unwrap();  
                match ontology_loader::load_ontology(file) {
                    Ok(ontology) => {
                        let hpo_arc = Arc::new(ontology);
                        let mut maxolyzer = maxolyzer_arc.lock().unwrap();
                        maxolyzer.set_hpo(hpo_arc);
                        app.emit("loadedHPO", "success").unwrap();  
                    },
                    Err(_) => { app.emit("loadedHPO", "failure").unwrap(); },
                }
            },
            None => {
                app.emit("loadedHPO", "failure").unwrap();
            }
        };
    });

    Ok(())
}



#[tauri::command]
async fn load_maxo(
    app: AppHandle,
    state: State<'_, Arc<Mutex<Maxolyzer>>>
) -> Result<(), String> {
    let maxolyzer_arc = Arc::clone(&state);
    std::thread::spawn(move || {
        match app.dialog().file().blocking_pick_file() {
            Some(file) => {
                app.emit("loadedMAxO", "loading").unwrap();  
                match ontology_loader::load_ontology(file) {
                    Ok(ontology) => {
                        let maxo_arc = Arc::new(ontology);
                        let mut maxolyzer = maxolyzer_arc.lock().unwrap();
                        maxolyzer.set_maxo(maxo_arc);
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
    state: State<'_, Arc<Mutex<Maxolyzer>>>
) -> Result<(), String> {
    let maxolyzer_arc = Arc::clone(&state);
    std::thread::spawn(move || {
        match app.dialog().file().blocking_pick_file() {
            Some(file) => {
                app.emit("loadedAnnots", "loading").unwrap();  
               
                let mut maxolyzer = maxolyzer_arc.lock().unwrap();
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
async fn save_annotations(app: AppHandle, state: State<'_, Mutex<Maxolyzer>>) -> Result<(), String> {
    let maxolyzer = state.lock().unwrap();
    /// Retrieve from maxoloz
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
    state: State<'_, Mutex<Maxolyzer>>,
    query: String) -> Vec<String> {
        let maxolyzer = state.lock().unwrap();
        let terms = maxolyzer.get_hpo_autocomplete();

    terms
        .into_iter()
        .filter(|t| t.to_lowercase().contains(&query.to_lowercase()))
        .cloned()
        .collect()
}
