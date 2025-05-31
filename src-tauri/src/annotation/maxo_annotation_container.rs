use ontolius::common::hpo::PHENOTYPIC_ABNORMALITY;
use ontolius::ontology::csr::FullCsrOntology;
use ontolius::ontology::{HierarchyWalks, OntologyTerms};
use ontolius::term::MinimalTerm;
use ontolius::TermId;
use crate::dto::term_dto::TermDto;

use super::maxo_annotation::MaxoAnnotation;
use super::maxo_relation::MaxoRelation;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;
use std::io::{Write, BufWriter};


pub struct MaxoAnnotationContainer {
    annotation_set: HashSet<MaxoAnnotation>,
    hpo_id_set: HashSet<TermId>,
    path: PathBuf,
    header_lines: Vec<String>
}


impl MaxoAnnotationContainer {

    pub fn new(lines: &Vec<String>, path: &Path) -> Result<Self, String> {
        let mut annot_set: HashSet<MaxoAnnotation> = HashSet::new();
        let expected_header_fields = vec!["hpo_id", "hpo_label", "predicate_id","maxo_id", "maxo_label", "creator_id"];
        let expected_header = expected_header_fields.join("\t");
        let mut headers = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            if i == 0 {
                if ! line.starts_with("#") {
                    return Err(format!("Malformed first line {line}"));
                }
                headers.push(line.clone());
            } else if i == 1 {
                if ! line.starts_with("#") { // todo - extract version
                    return Err(format!("Malformed first line {line}"));
                }
                headers.push(line.clone());
            }  else if i == 2 {
                if line != &expected_header {
                    return Err(format!("Malformed MAxO diagnostic header: '{line}'"));
                }
                headers.push(line.clone());
            } else {
                let annot = MaxoAnnotation::from_row(line)?;
                annot_set.insert(annot);
            }
        }
        let mut hpo_id_set: HashSet<TermId> = HashSet::new();
        for annot in &annot_set {
            let tid = annot.get_hpo_term_id();
            hpo_id_set.insert(tid);
        }
        Ok(Self { 
            annotation_set: annot_set,
            hpo_id_set: hpo_id_set,
            path: path.to_path_buf(),
            header_lines: headers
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
        Self::new(&lines, path)  
    }

    pub fn annotated_hpo_count(&self) -> usize {
        return self.hpo_id_set.len();
    }

    pub fn annotation_count(&self) -> usize {
        self.annotation_set.len()
    }

    pub fn get_next_unannotated_hpo(&self, hpo: Arc<FullCsrOntology>) -> Result<String, String> {
        for term_id in hpo.iter_descendant_ids(&PHENOTYPIC_ABNORMALITY) {
            if ! self.hpo_id_set.contains(term_id) {
                match hpo.term_by_id(term_id) {
                    Some(term) => {
                        let name = term.name();
                        let hpo_string = format!("{} - {}", term_id.to_string(), term.name());
                        return Ok(hpo_string);
                    },
                    None => return Err(format!("Could not find term for {term_id}")),
                }
            }
        }
        Ok("No unannotated term found".to_string())
    }


    pub fn add_annotation(&mut self,
        hpo_dto: &TermDto, 
        maxo_dto: &TermDto, 
        relation: MaxoRelation,
        orcid: &str) -> i32 {
            let annot: MaxoAnnotation = MaxoAnnotation::from_dto(hpo_dto.clone(), maxo_dto.clone(), relation, orcid);
            if self.annotation_set.contains(&annot) {
                return 0;
            }
            let hpo_id = TermId::from_str(&hpo_dto.primary_tid).map_err(|e|e.to_string());
            if hpo_id.is_err() {
                return 0; // should not happen
            }
            let hpo_id = hpo_id.unwrap();
            self.annotation_set.insert(annot);
            let was_removed = self.hpo_id_set.remove(&hpo_id); // We are done with annotating this HPO term
            if ! was_removed {
                println!("[WARNING] could not remove from hpo id set size {}: '{}'", self.hpo_id_set.len(), &hpo_id);
                for hpo_id in &self.hpo_id_set {
                println!("HPO ID SET '{}'", hpo_id);
                }
            }
            1
        }
    
    pub fn get_sorted_annotations(&self) -> Vec<MaxoAnnotation> {
        let mut annot_list: Vec<_> = self.annotation_set.iter().cloned().collect();
        annot_list.sort();
        annot_list
    }


    pub fn write_to_file(&self) -> std::io::Result<()> {
        let file = File::create(self.path.clone())?; 
        let mut writer = BufWriter::new(file);
        let annot_list = self.get_sorted_annotations();
        for line in &self.header_lines {
            writeln!(writer, "{}", line)?;
        }
        for annot in annot_list {
            let line = annot.to_row().join("\t");
            writeln!(writer, "{}", line)?;
        }
        Ok(())
    }

    pub fn update_annotations(&mut self, annotation_list: Vec<MaxoAnnotation>) {
        self.annotation_set = annotation_list.into_iter().collect();
    }

    pub fn get_path(&self) -> PathBuf {
        self.path.clone()
    }

}