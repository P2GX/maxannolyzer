use std::{collections::HashSet, ptr::addr_eq, str::FromStr, sync::Arc};

use ontolius::{common::hpo, ontology::{csr::FullCsrOntology, OntologyTerms}, term::MinimalTerm, TermId};

use crate::dto::term_dto::TermDto;

use super::{maxo_annotation::MaxoAnnotation, maxo_annotation_container::MaxoAnnotationContainer};



pub struct AnnotationQc {
    hpo: Arc<FullCsrOntology>,
    maxo: Arc<FullCsrOntology>,
}


impl AnnotationQc {

    pub fn new(hpo: Arc<FullCsrOntology>, maxo: Arc<FullCsrOntology>) -> Self {
        Self { hpo, maxo}
    }

    fn header() -> &'static str{
        let html = r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>QC Window</title>
        </head>
        <body>
    "#;
    html
    }

    fn footer() -> &'static str{
        let html = r#"
        </body>
        </html>
        "#;
        html
    }



    fn check_maxo_terms(&self, annotation_list: &Vec<MaxoAnnotation>) -> Vec<String> {
        let mut maxo_id_set: HashSet<String> = HashSet::new();
        let mut results: Vec<String> = Vec::new();
        for annot in annotation_list {
            let maxo_id = annot.maxo_id();
            let term_id = TermId::from_str(maxo_id);
            if let Ok(tid) = term_id {
                match self.maxo.term_by_id(&tid) {
                    Some(term) => {
                        let name = term.name();
                        if name != annot.maxo_label() {
                            results.push(format!("Unexpected label for {}: Got '{}' but should have '{}' for annotation {}",
                                maxo_id, annot.maxo_label(), name, annot));
                        } else {
                            maxo_id_set.insert(maxo_id.to_string()); // everything OK with this line
                        }
                    },
                    None => {
                        results.push(format!("Could not create TermId from '{maxo_id} for annotation {annot}'"));
                    },
                }
            } else {
                results.push(format!("Could not identify MAxO id '{maxo_id} for annotation {annot}'"));
            }
        }
        results.push(format!("Total of {} valid and {} invalid MAxO terms found in MAxO diagnostic annotations", maxo_id_set.len(), results.len()));

        results
    }




    fn check_hpo_terms(&self, annotation_list: &Vec<MaxoAnnotation>) -> Vec<String> {
        let mut hpo_id_set: HashSet<String> = HashSet::new();
        let mut results: Vec<String> = Vec::new();
        for annot in annotation_list {
            let hpo_id = annot.hpo_id();
            let term_id = TermId::from_str(hpo_id);
            if let Ok(tid) = term_id {
                match self.hpo.term_by_id(&tid) {
                    Some(term) => {
                        let name = term.name();
                        if name != annot.hpo_label() {
                            results.push(format!("Unexpected label for {}: Got '{}' but should have '{}' for annotation {}",
                                hpo_id, annot.hpo_label(), name, annot));
                        } else {
                            hpo_id_set.insert(hpo_id.to_string()); // everything OK with this line
                        }
                    },
                    None => {
                        results.push(format!("Could not create TermId from '{hpo_id}' for {annot}"));
                    },
                }
            } else {
                results.push(format!("Could not identify HPO id '{hpo_id}' for {annot}"));
            }
        }
        results.push(format!("Total of {} valid and {} invalid HPO terms found in MAxO diagnostic annotations", hpo_id_set.len(), results.len()));

        results
    }


    pub fn check_relations(&self, annotation_list: &Vec<MaxoAnnotation>) -> String {
        let mut n_observed = 0;
        let mut n_prenatal = 0;
        for annot in annotation_list {
            if annot.is_prenatal() {
                n_prenatal += 1;
            } else {
                n_observed += 1;
            }
        };
        format!("Observable: {}; prenatal: {}", n_observed, n_prenatal)
    }


    pub fn do_qc(&self, annotation_list: &Vec<MaxoAnnotation>) -> String {
        let mut results: Vec<String> = Vec::new();
        results.push(format!("Total diagnostic MAxO annotations: {}", annotation_list.len()));
        results.push(format!("Total HPO terms: {}", self.hpo.len()));
        results.push(format!("Total MAxO terms: {}", self.maxo.len()));
        results.extend(self.check_hpo_terms(annotation_list));
        results.extend(self.check_maxo_terms(annotation_list));
        results.push(self.check_relations(annotation_list));

        let content = format!(
            "<h1>QC Report</h1><ul>{}</ul>",
            results
                .iter()
                .map(|item| format!("<li>{}</li>", item))
                .collect::<Vec<_>>()
                .join("")
        );
        format!("{}{}{}", Self::header(), content, Self::footer())
    }

    fn get_current_hpo_id_and_label(&self, annotation: &MaxoAnnotation) ->  Result<TermDto, String>  {
        let hpo_id = annotation.hpo_id();
        let tid = TermId::from_str(hpo_id).map_err(|e| e.to_string())?;
        match self.hpo.primary_term_id(&tid) {
            Some(primary_tid) => {
                match self.hpo.term_by_id(primary_tid) {
                    Some(term) => {return Ok(TermDto::new(primary_tid, term.name()));},
                    None => {return Err(format!("Could not find term for '{hpo_id}' for annotation {annotation}"));},
                }
            },
            None => Err(format!("Could not find primary id for Human Phenotype Ontology Term '{hpo_id}' for annotation {annotation}")),
        }
    }

    fn get_current_maxo_id_and_label(&self, annotation: &MaxoAnnotation) ->  Result<TermDto, String>  {
        let maxo_id = annotation.maxo_id();
        let tid = TermId::from_str(maxo_id).map_err(|e| e.to_string())?;
        match self.maxo.primary_term_id(&tid) {
            Some(primary_tid) => {
                match self.maxo.term_by_id(primary_tid) {
                    Some(term) => {return Ok(TermDto::new(primary_tid, term.name()));},
                    None => {return Err(format!("Could not find term for '{maxo_id}' for annotation {annotation}"));},
                }
            },
            None => Err(format!("Could not find primary id for Medical Action Ontology Term '{maxo_id}' for annotation {annotation}")),
        }
    }

    


    pub fn cleanup(&self, container: &mut MaxoAnnotationContainer) -> Result<String, String> {
        let mut n_updated_annots: u32 = 0;
        let mut updated_annotations: Vec<MaxoAnnotation> = Vec::new();
        for annot in container.get_sorted_annotations() {
            let relation = annot.get_relation();
            let creator_id = annot.creator_id();
            let hpo = self.get_current_hpo_id_and_label(&annot)?;
            let maxo = self.get_current_maxo_id_and_label(&annot)?;
            let updated_annot = MaxoAnnotation::from_dto(hpo,  maxo, relation,creator_id);
            if updated_annot != annot {
                n_updated_annots += 1;
            }
            updated_annotations.push(updated_annot);
        }

        let content = format!(
            "<h1>QC Cleanup Report</h1><ul><li>Updated {} annotations our of {}</li></ul>",
            n_updated_annots, updated_annotations.len()
        );
        container.update_annotations(updated_annotations);
        Ok(format!("{}{}{}", Self::header(), content, Self::footer()))
    }
    
}


// region:    --- Tests

#[cfg(test)]
mod tests {
    type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>; // For tests.

    use super::*;

    #[test]
    fn test_maxo_ctor() -> Result<()> {
        let maxo_id = TermId::from_str("MAXO:0010357");
        assert!(maxo_id.is_ok());
    
        Ok(())
    }
}

// endregion: --- Tests