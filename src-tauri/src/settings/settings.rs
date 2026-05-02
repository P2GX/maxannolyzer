//! Module to persist settings including the location of the hp.json file
//!

use dirs::home_dir;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};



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
        let dirpath = Self::settings_directory_path()?;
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

    fn settings_directory_path() -> Result<PathBuf, String> {
        let path = home_dir();
        match path {
            Some (dir_path) => Ok(dir_path),
            None => Err(format!("Could not find home directory path"))
        }
    }
    fn get_config_path() -> Result<PathBuf, String> {
        match home_dir() {
            Some(mut home) => {
                home.push(".maxannolyzer");
                Ok(home)
            }
            None => Err(format!("Could not determine home directory"))
        }
    }

    pub fn get_omit_file_path() -> Result<PathBuf, String> {
        let mut config_p = Self::settings_directory_path()?;
        config_p.push("omitted_hpo_terms.txt");
        if !config_p.exists() {
            let mut file =OpenOptions::new()
                .write(true)
                .create(true)
                .open(&config_p)
                .map_err(|e| format!("Failed to create omit file: {}", e))?;
            writeln!(file, "hpo.id\thpo.label").map_err(|e| e.to_string())?;
        }
        Ok(config_p)
    }

    fn get_config_file() -> Result<PathBuf, String> {
        let mut config_file = Self::get_config_path()?;
        config_file.push("settings.toml"); // ~/.hpocurator/settings.toml
        Ok(config_file)
    }

 

    fn ensure_config_directory() -> Result<(), String> {
        let config_dir = Self::get_config_path()?;
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir).expect("Failed to create config directory");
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
        let _ = Self::ensure_config_directory();
        let path = Self::get_config_file();
        if path.is_err() {
            return Settings::empty();
        }
        let path = path.unwrap();
    
        if !path.exists() {
            // Write default settings if file doesn't exist
            let default_settings = Settings::empty();
            let toml_string = toml::to_string_pretty(&default_settings)
                .expect("Could not serialize default settings");
            fs::write(&path, toml_string).expect("Could not write settings file");
            return default_settings;
        }
    
        // Read and parse existing settings
        let mut contents = String::new();
        File::open(&path)
            .expect("Could not open settings file")
            .read_to_string(&mut contents)
            .expect("Could not read settings file");
    
        toml::from_str(&contents).expect("Could not parse settings TOML")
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
        let _ = Settings::ensure_config_directory().unwrap();
        Settings::load_settings()
    }
}








