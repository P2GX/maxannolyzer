use ontolius::TermId;
use tauri_plugin_fs::FilePath;

use super::maxo_annotation::MaxoAnnotation;

use std::collections::HashSet;
use std::fmt::format;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};



pub struct MaxoAnnotationContainer {
    annotations: Vec<MaxoAnnotation>,
    hpo_id_set: HashSet<TermId>
}


impl MaxoAnnotationContainer {

    pub fn new(lines: &Vec<String>) -> Result<Self, String> {
        let mut annots: Vec<MaxoAnnotation> = Vec::with_capacity(lines.len());
        let expected_header_fields = vec!["hpo_id", "hpo_label", "predicate_id","maxo_id", "maxo_label", "creator_id"];
        let expected_header = expected_header_fields.join("\t");

        for (i, line) in lines.iter().enumerate() {
            if i == 0 {
                if ! line.starts_with("#") {
                    return Err(format!("Malformed first line {line}"));
                }
            } else if i == 1 {
                if ! line.starts_with("#") { // todo - extract version
                    return Err(format!("Malformed first line {line}"));
                }
            }  else if i == 2 {
                if line != &expected_header {
                    return Err(format!("Malformed MAxO diagnostic header: '{line}'"));
                }
            } else {
                println!("MAXO: {line}");
                let annot = MaxoAnnotation::from_row(line)?;
                annots.push(annot);
            }
        }
        let mut hpo_id_set: HashSet<TermId> = HashSet::new();
        for annot in &annots {
            let tid = annot.get_hpo_term_id();
            hpo_id_set.insert(tid);
        }
        Ok(Self { 
            annotations: annots,
            hpo_id_set: hpo_id_set
        })
    }



pub fn init_from_path(path: &Path) -> Result<MaxoAnnotationContainer, String>
{
    let file = File::open(path).map_err(|e| format!("Failed to open file: {}", e))?;
    let reader = BufReader::new(file);
    let lines = reader
        .lines()
        .collect::<Result<Vec<String>, _>>()
        .map_err(|e| format!("Failed to read lines: {}", e))?;
    println!("MaxoAnnotationContainer::init_from_path got {} lines", lines.len());
    Self::new(&lines)  
}

pub fn annotated_hpo_count(&self) -> usize {
    return self.hpo_id_set.len();
}

pub fn annotation_count(&self) -> usize {
    self.annotations.len()
}



}