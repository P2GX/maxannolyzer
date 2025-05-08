use std::fs::File;

use ontolius::{io::OntologyLoaderBuilder, ontology::csr::FullCsrOntology};
use tauri_plugin_fs::FilePath;



pub fn load_ontology(file_path: FilePath) -> Result<FullCsrOntology, String> {
    match file_path.as_path() {
        Some(fpath) => {
            let loader = OntologyLoaderBuilder::new().obographs_parser().build();
            let ontology: FullCsrOntology = loader
                            .load_from_path(fpath)
                            .expect("Could not load {file_path}");
            return Ok(ontology);
        },
        None => {
            return Err(format!("{file_path} is invalid"));
        },
    }
}

/* 
pub fn load_maxo_dx_annots(file_path: FilePath) -> Result<Vec<String>, String> {
    match file_path.as_path() {
        Some(fpath) => {
            let f = File::open(fpath);
            let reader = std::io::BufReader::new(f);
            let mut lines: Vec<String> = Vec::new();
            for line in reader.into_iter() {
                lines.push(line);
            }
            return Ok(lines);
        },
        None => {
            return Err(format!("{file_path} is invalid"));
        }
    }
}
*/