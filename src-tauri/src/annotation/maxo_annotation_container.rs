use ontolius::common::hpo::PHENOTYPIC_ABNORMALITY;
use ontolius::ontology::csr::FullCsrOntology;
use ontolius::ontology::{TaxonomyWalk, OntologyTerms};
use ontolius::term::MinimalTerm;
use ontolius::TermId;
use crate::dto::term_dto::TermDto;

use super::maxo_annotation::MaxoAnnotation;
use super::maxo_relation::MaxoRelation;
use super::ontology_update::{Status, TermIndex};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;
use std::sync::Arc;
use std::io::{Write, BufWriter};
use once_cell::sync::Lazy;

static EXPECTED_HEADER_FIELDS: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "hpo_id",
        "hpo_label",
        "predicate_id",
        "maxo_id",
        "maxo_label",
        "creator_id",
    ]
});

/// Counts over the descendants of Phenotypic abnormality
#[derive(Debug, serde::Serialize)]
pub struct HpoProgress {
    /// without an annotation and not skipped: what "Next unannotated" still has to offer
    pub remaining: usize,
    /// skipped and still without an annotation
    pub skipped: usize,
    pub total: usize,
}

pub struct MaxoAnnotationContainer {
    annotation_set: HashSet<MaxoAnnotation>,
    hpo_id_annotated_set: HashSet<TermId>,
    path: PathBuf,
    header_lines: Vec<String>,
    omitted_file: PathBuf,
    omitted_map: HashMap<String, String>
}


impl MaxoAnnotationContainer {

    pub fn from_paths(annot_path: &PathBuf, omit_path: &PathBuf)
        -> Result<Self, String> {
        let mut annot_set: HashSet<MaxoAnnotation> = HashSet::new();
        let expected_header = EXPECTED_HEADER_FIELDS.join("\t");
        let mut headers = Vec::new();
        let file = File::open(annot_path).map_err(|e| format!("Failed to open file: {}", e))?;
        let reader = BufReader::new(file);
        let lines = reader
            .lines()
            .collect::<Result<Vec<String>, _>>()
            .map_err(|e| format!("Failed to read lines: {}", e))?;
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
                annot.hpo_id().parse::<TermId>()
                    .map_err(|_| format!("Line {}: bad HPO id '{}'", i + 1, annot.hpo_id()))?;
                annot_set.insert(annot);
            }
        }
        let omit_map = Self::input_omitted_map(&omit_path)?;

        let mut hpo_id_set: HashSet<TermId> = HashSet::new();
        for annot in &annot_set {
            let tid = annot.get_hpo_term_id();
            hpo_id_set.insert(tid);
        }
        Ok(Self {
            annotation_set: annot_set,
            hpo_id_annotated_set: hpo_id_set,
            path: annot_path.clone(),
            header_lines: headers,
            omitted_file: omit_path.clone(),
            omitted_map: omit_map
        })
    }


    pub fn get_annots_for_hpo(&self, term_id: &str) -> Vec<MaxoAnnotation> {
        let annots = self.annotation_set.iter()
            .filter(|a|  a.hpo_id() == term_id)
            .cloned()
            .collect();
        return annots;
    }

    pub fn get_annots_for_maxo(&self, term_id: &str) -> Vec<MaxoAnnotation> {
        let annots = self.annotation_set.iter()
            .filter(|a|  a.maxo_id() == term_id)
            .cloned()
            .collect();
        return annots;
    }



    pub fn annotated_hpo_count(&self) -> usize {
        return self.hpo_id_annotated_set.len();
    }

    pub fn annotation_count(&self) -> usize {
        self.annotation_set.len()
    }

    pub fn input_omitted_map(filename: &PathBuf) -> Result<HashMap<String, String>, String> {
        let mut omit_map: HashMap<String, String> = HashMap::new();
        let problem = |e: io::Error| format!("Could not read {}: {e}", filename.display());
        let file = match File::open(filename) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(omit_map),
            Err(e) => return Err(problem(e)),
        };
        for line in io::BufReader::new(file).lines() {
            // stop rather than skip: saving a partial list would erase the rest
            let line = line.map_err(problem)?;
            let mut parts = line.split('\t');
            if let (Some(key), Some(value)) = (parts.next(), parts.next()) {
                omit_map.insert(key.to_string(), value.to_string());
            }
        }
        Ok(omit_map)
    }

    pub fn omit_term(&mut self, term: TermDto) {
        self.omitted_map.insert(term.tid(), term.label());
    }

    /// Skipped terms that still have no annotation, as "id - label"
    pub fn get_skipped_terms(&self) -> Vec<String> {
        let annotated: HashSet<&str> = self.annotation_set.iter().map(|a| a.hpo_id()).collect();
        let mut skipped: Vec<String> = self.omitted_map.iter()
            .filter(|(id, _)| !annotated.contains(id.as_str()))
            .map(|(id, label)| format!("{id} - {label}"))
            .collect();
        skipped.sort();
        skipped
    }

    pub fn hpo_progress(&self, hpo: &FullCsrOntology) -> HpoProgress {
        let terms: HashSet<&TermId> = hpo.iter_descendant_ids(&PHENOTYPIC_ABNORMALITY).collect();
        let mut progress = HpoProgress { remaining: 0, skipped: 0, total: terms.len() };
        for term_id in terms {
            if self.hpo_id_annotated_set.contains(term_id) {
                continue;
            }
            if self.omitted_map.contains_key(&term_id.to_string()) {
                progress.skipped += 1;
            } else {
                progress.remaining += 1;
            }
        }
        progress
    }

    pub fn get_next_unannotated_hpo(&self, hpo: Arc<FullCsrOntology>) -> Result<String, String> {
        for term_id in hpo.iter_descendant_ids(&PHENOTYPIC_ABNORMALITY) {
            if self.omitted_map.contains_key(&term_id.to_string()) {
                continue;
            }
            if ! self.hpo_id_annotated_set.contains(term_id) {
                match hpo.term_by_id(term_id) {
                    Some(term) => {
                        let name = term.name();
                        let hpo_string = format!("{} - {}", term_id.to_string(), name);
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
            let hpo_id = hpo_dto.primary_id().clone();
            self.annotation_set.insert(annot);
            self.hpo_id_annotated_set.insert(hpo_id); // We are done with annotating this HPO term
            1
        }

    /// Remove one annotation. Returns false if there was no exact match.
    pub fn remove_annotation(&mut self, annot: &MaxoAnnotation) -> bool {
        if !self.annotation_set.remove(annot) {
            return false;
        }
        // if that was the last one for this HPO term, the term counts as unannotated again
        if !self.annotation_set.iter().any(|a| a.hpo_id() == annot.hpo_id()) {
            self.hpo_id_annotated_set.remove(&annot.get_hpo_term_id());
        }
        true
    }

    /// Swap one MAxO term for another in the annotations of the given HPO terms that have the
    /// same relation. Returns the number of annotations changed.
    pub fn replace_maxo(
        &mut self,
        hpo_ids: &HashSet<String>,
        old_maxo_id: &str,
        relation: MaxoRelation,
        new_maxo: &TermDto,
        orcid: &str,
    ) -> usize {
        let old: Vec<MaxoAnnotation> = self.annotation_set.iter()
            .filter(|a| a.maxo_id() == old_maxo_id
                && a.get_relation() == relation
                && hpo_ids.contains(a.hpo_id()))
            .cloned()
            .collect();
        for annot in &old {
            self.annotation_set.remove(annot);
            let mut new = MaxoAnnotation::from_dto(
                TermDto::new(&annot.get_hpo_term_id(), annot.hpo_label()),
                new_maxo.clone(),
                relation.clone(),
                orcid,
            );
            // if the new term is already annotated, the two rows become one
            let exists = self.annotation_set.iter().any(|a| a.hpo_id() == new.hpo_id()
                && a.maxo_id() == new.maxo_id()
                && a.get_relation() == relation);
            if !exists {
                self.annotation_set.insert(std::mem::replace(&mut new, annot.clone()));
            }
        }
        old.len()
    }

    pub fn get_sorted_annotations(&self) -> Vec<MaxoAnnotation> {
        let mut annot_list: Vec<_> = self.annotation_set.iter().cloned().collect();
        annot_list.sort();
        annot_list
    }

    pub fn serialize(&self) -> Result<(),String> {
        self.serialize_annots().map_err(|e| e.to_string())?;
        self.serialize_omits().map_err(|e| e.to_string())?;
        Ok(())
    }


    pub fn serialize_annots(&self) -> std::io::Result<()> {
        let tmp = self.path.with_extension("tmp");
        let mut writer = BufWriter::new(File::create(&tmp)?);
        for line in &self.header_lines {
            writeln!(writer, "{}", line)?;
        }
        for annot in self.get_sorted_annotations() {
            writeln!(writer, "{}", annot.to_row().join("\t"))?;
        }
        Self::commit(writer, &tmp, &self.path)
    }

    fn serialize_omits(&self) -> std::io::Result<()> {
        let tmp = self.omitted_file.with_extension("tmp");
        let mut writer = BufWriter::new(File::create(&tmp)?);
        for (key, value) in &self.omitted_map {
            writeln!(writer, "{}\t{}", key, value)?;
        }
        Self::commit(writer, &tmp, &self.omitted_file)
    }

    /// Flush to disk, then swap the new file in with a single rename
    fn commit(writer: BufWriter<File>, tmp: &PathBuf, target: &PathBuf) -> std::io::Result<()> {
        writer.into_inner()?.sync_all()?;
        std::fs::rename(tmp, target)
    }



    pub fn update_annotations(&mut self, annotation_list: Vec<MaxoAnnotation>) {
        self.annotation_set = annotation_list.into_iter().collect();
        self.hpo_id_annotated_set = self.annotation_set.iter().map(|a| a.get_hpo_term_id()).collect();
    }

    /// Bring the list of omitted terms up to date as well
    pub fn update_omitted(&mut self, hpo: &TermIndex) {
        self.omitted_map = std::mem::take(&mut self.omitted_map)
            .into_iter()
            .map(|(id, label)| match hpo.status(&id, &label) {
                Status::Update { id, label } => (id, label),
                _ => (id, label),
            })
            .collect();
    }

    pub fn get_path(&self) -> PathBuf {
        self.path.clone()
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replace_maxo() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("maxo-replace-{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join("annotations.tsv");
        let row = |hpo: &str, maxo: &str| format!("{hpo}\tx\tis_observable_through\t{maxo}\tm\tORCID:0");
        let lines = [
            "#description".to_string(),
            "#version".to_string(),
            EXPECTED_HEADER_FIELDS.join("\t"),
            row("HP:0000001", "MAXO:0000001"),
            row("HP:0000002", "MAXO:0000001"),
            row("HP:0000002", "MAXO:0000002"), // already has the new term
            row("HP:0000003", "MAXO:0000001"), // not in the list of HPO terms
        ];
        std::fs::write(&path, lines.join("\n")).map_err(|e| e.to_string())?;
        let mut container = MaxoAnnotationContainer::from_paths(&path, &dir.join("omit.tsv"))?;
        let ids = HashSet::from(["HP:0000001".to_string(), "HP:0000002".to_string()]);
        let new_maxo = TermDto::from_string("MAXO:0000002 - child".to_string())?;

        let n = container.replace_maxo(&ids, "MAXO:0000001", MaxoRelation::Observable, &new_maxo, "ORCID:1");

        assert_eq!(n, 2);
        assert_eq!(container.annotation_count(), 3);
        assert_eq!(container.get_annots_for_maxo("MAXO:0000002").len(), 2);
        assert_eq!(container.get_annots_for_maxo("MAXO:0000001").len(), 1);
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())
    }
}
