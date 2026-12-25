//! Module to persist settings including the location of the hp.json file
//!

use dirs::home_dir;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};



const OMIT_FILE: &str = "omitted_hpo_terms.txt";
const CONFIG_DIR: &str = ".maxodx-curator";
/// the folder used while the app was called maxannolyzer
const OLD_CONFIG_DIR: &str = ".maxannolyzer";

#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
    omitted_map_file: Option<String>,
    hp_json_file: Option<String>,
    maxo_json_file: Option<String>,
    annotation_file: Option<String>,
    orcid_id: Option<String>
}

impl Settings {
    
    fn empty() -> Self {
        Self {
            omitted_map_file: None,
            hp_json_file: None,
            maxo_json_file: None,
            annotation_file: None,
            orcid_id: None,
        }
    }

    pub fn get_all_settings(&self) -> Result<HashMap<String, String>, String> {
        let mut settings: HashMap<String, String> = HashMap::new();
        let dirpath = Self::get_config_path()?;
        let omitpath = Self::get_omit_file_path()?;

        let hppath = self.hp_json_file.clone().unwrap_or("n/a".to_string());
        let maxopath = self.maxo_json_file.clone().unwrap_or("n/a".to_string());
        let annotpath = self.annotation_file.clone().unwrap_or("n/a".to_string());
        let orcid = self.orcid_id.clone().unwrap_or("n/a".to_string());
        settings.insert("Settings directory".to_string(), dirpath.to_string_lossy().to_string());
        settings.insert("Omitted file path".to_string(), omitpath.to_string_lossy().to_string());
        settings.insert("HP json file".to_string(), hppath);
        settings.insert("MAXO json file".to_string(), maxopath);
        settings.insert("Annotation file".to_string(), annotpath);
        settings.insert("App Version".to_string(), env!("CARGO_PKG_VERSION").to_string());
        settings.insert("ORCID".to_string(), orcid);

    Ok(settings)
}

    fn home_directory() -> Result<PathBuf, String> {
        let path = home_dir();
        match path {
            Some (dir_path) => Ok(dir_path),
            None => Err(format!("Could not find home directory path"))
        }
    }
    fn get_config_path() -> Result<PathBuf, String> {
        match home_dir() {
            Some(mut home) => {
                home.push(CONFIG_DIR);
                Ok(home)
            }
            None => Err(format!("Could not determine home directory"))
        }
    }

    pub fn get_omit_file_path() -> Result<PathBuf, String> {
        Self::ensure_config_directory()?;
        let omit_path = Self::get_config_path()?.join(OMIT_FILE);
        if !omit_path.exists() {
            // earlier versions kept the list loose in the home directory
            let old_path = Self::home_directory()?.join(OMIT_FILE);
            if old_path.exists() {
                fs::rename(&old_path, &omit_path)
                    .map_err(|e| format!("Failed to move {}: {e}", old_path.display()))?;
            } else {
                fs::write(&omit_path, "hpo.id\thpo.label\n")
                    .map_err(|e| format!("Failed to create omit file: {e}"))?;
            }
        }
        Ok(omit_path)
    }

    fn get_config_file() -> Result<PathBuf, String> {
        let mut config_file = Self::get_config_path()?;
        config_file.push("settings.toml"); // ~/.hpocurator/settings.toml
        Ok(config_file)
    }

 

    fn ensure_config_directory() -> Result<(), String> {
        let config_dir = Self::get_config_path()?;
        let old_dir = Self::home_directory()?.join(OLD_CONFIG_DIR);
        if !config_dir.exists() && old_dir.exists() {
            // keep the settings and the skipped terms
            fs::rename(&old_dir, &config_dir)
                .map_err(|e| format!("Failed to move {}: {e}", old_dir.display()))?;
        }
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)
                .map_err(|e| format!("Failed to create config directory: {e}"))?;
        }
        Ok(())
    }


    pub fn set_hp_json_path(&mut self, hp_json: &str) -> Result<(), String> {
        let path = Path::new(hp_json);
        if ! path.is_file() {
            return Err(format!("Did not find file at {hp_json}"));
        }
        self.hp_json_file = Some(hp_json.to_string());
        self.save_settings()?;
        Ok(())
    }

    pub fn set_maxo_json_path(&mut self, maxo_json: &str) -> Result<(), String> {
         let path = Path::new(maxo_json);
        if ! path.is_file() {
            return Err(format!("Did not find file at {maxo_json}"));
        }
        self.maxo_json_file = Some(maxo_json.to_string());
        self.save_settings()?;
        Ok(())
    }

     pub fn set_annotation_path(&mut self, annots_tsv: &str) -> Result<(), String> {
         let path = Path::new(annots_tsv);
        if ! path.is_file() {
            return Err(format!("Did not find file at {annots_tsv}"));
        }
        self.annotation_file = Some(annots_tsv.to_string());
        self.save_settings()?;
        Ok(())
    }

    pub fn get_hp_json_path(&self) -> Result<String, String> {
        match &self.hp_json_file {
            Some (hp_json) => Ok(hp_json.clone()),
            None => Err(format!("hp.json file not initialized"))
        }
    }

     pub fn get_maxo_json_path(&self) -> Result<String, String> {
        match &self.maxo_json_file {
            Some (json) => Ok(json.clone()),
            None => Err(format!("maxo.json file not initialized"))
        }
    }

    pub fn get_annotation_file_path(&self) -> Result<String, String> {
        match &self.annotation_file {
            Some(annot) => Ok(annot.clone()),
            None => Err("Annotation file not initialized".to_string())
            
        }
    }

     pub fn get_orcid(&self) -> Result<String, String> {
        match &self.orcid_id {
            Some (orc) => Ok(orc.clone()),
            None => Err(format!("ORCID not initialized"))
        }
    }

    pub fn save_biocurator_orcid(&mut self, orcid: String) -> Result<(), String> {
        self.orcid_id = Some(orcid);
        self.save_settings()?;
        Ok(())
    } 


    pub fn load_settings() -> Settings {
        if let Err(e) = Self::ensure_config_directory() {
            eprintln!("{e}");
            return Settings::empty();
        }
        let Ok(path) = Self::get_config_file() else {
            return Settings::empty();
        };
        if !path.exists() {
            return Settings::empty();
        }
        let parsed = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| toml::from_str(&text).map_err(|e| e.to_string()));
        match parsed {
            Ok(settings) => settings,
            Err(e) => {
                // keep the damaged file for inspection and start afresh
                eprintln!("Ignoring damaged settings file {}: {e}", path.display());
                let _ = fs::rename(&path, path.with_extension("toml.bad"));
                Settings::empty()
            }
        }
    }

    pub fn save_settings(&self) -> Result<(), String> {
        let config_file = Self::get_config_file()?;
        let toml_string = toml::to_string_pretty(&self)
            .map_err(|e| format!("Could not serialize settings: {}", e))?;
        let mut file = File::create(config_file)
            .map_err(|e| format!("Could not create settings file: {}", e))?;

        file.write_all(toml_string.as_bytes())
            .map_err(|e| format!("Could not write to settings file: {}", e))?;
        Ok(())
    }


}


impl Default for Settings {
    
    fn default() -> Self {
        Settings::load_settings()
    }
}








