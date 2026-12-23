use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;

use ontolius::{io::OntologyLoaderBuilder, ontology::{csr::FullCsrOntology, OntologyTerms}, TermId};
use tauri_plugin_fs::FilePath;

/// A term that only the right ontology contains
const HPO_ROOT: &str = "HP:0000118"; // Phenotypic abnormality
const MAXO_ROOT: &str = "MAXO:0000003"; // diagnostic procedure

pub fn load_hpo_file(file: FilePath) -> Result<FullCsrOntology, String> {
    let ontology = load_ontology(file, HPO_ROOT, "HPO (hp.json)")?;
    // maxo.json imports some HPO terms, including the root, so check for MAxO too
    let maxo_root: TermId = MAXO_ROOT.parse().map_err(|_| format!("Bad term id {MAXO_ROOT}"))?;
    if ontology.term_by_id(&maxo_root).is_some() {
        return Err("This is maxo.json, not HPO (hp.json)".to_string());
    }
    Ok(ontology)
}

pub fn load_maxo_file(file: FilePath) -> Result<FullCsrOntology, String> {
    load_ontology(file, MAXO_ROOT, "MAxO (maxo.json)")
}

fn load_ontology(file: FilePath, root: &str, expected: &str) -> Result<FullCsrOntology, String> {
    let path: PathBuf = file
        .as_path()
        .ok_or_else(|| format!("{file} is not a valid path"))?
        .to_path_buf();
    // ontolius panics on some malformed documents, so catch that as well as ordinary errors
    let loaded = panic::catch_unwind(AssertUnwindSafe(|| {
        let loader = OntologyLoaderBuilder::new().obographs_parser().build();
        let result: Result<FullCsrOntology, _> = loader.load_from_path(&path);
        result.map_err(|e| e.to_string())
    }));
    let ontology = match loaded {
        Ok(Ok(ontology)) => ontology,
        Ok(Err(e)) => return Err(format!("Could not read {}: {e}", path.display())),
        Err(_) => return Err(format!("Could not read {}: not a valid ontology file", path.display())),
    };
    let root_id: TermId = root.parse().map_err(|_| format!("Bad term id {root}"))?;
    if ontology.term_by_id(&root_id).is_none() {
        return Err(format!("{} is not {expected}", path.display()));
    }
    Ok(ontology)
}
