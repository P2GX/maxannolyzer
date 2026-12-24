use super::maxolyzer::count_terms;
use std::{collections::HashSet, str::FromStr, sync::Arc};

use ontolius::{ontology::{csr::FullCsrOntology, OntologyTerms}, term::MinimalTerm, TermId};

use crate::dto::qc_entry::QcReportEntry;

use super::maxo_annotation::MaxoAnnotation;



pub struct AnnotationQc {
    hpo: Arc<FullCsrOntology>,
    maxo: Arc<FullCsrOntology>,
}


impl AnnotationQc {

    pub fn new(hpo: Arc<FullCsrOntology>, maxo: Arc<FullCsrOntology>) -> Self {
        Self { hpo, maxo}
    }

   
    fn check_maxo_terms(&self, annotation_list: &Vec<MaxoAnnotation>) -> Vec<QcReportEntry> {
        let mut maxo_id_set: HashSet<String> = HashSet::new();
        let mut qc_results: Vec<QcReportEntry> = Vec::new();
        for annot in annotation_list {
            let maxo_id = annot.maxo_id();
            let term_id = TermId::from_str(maxo_id);
            if let Ok(tid) = term_id {
                match self.maxo.term_by_id(&tid) {
                    Some(term) => {
                        let name = term.name();
                        if name != annot.maxo_label() {
                              qc_results.push(QcReportEntry::error(
                                format!("Unexpected label for {}", maxo_id), 
                                format!("Got '{}' but should have '{}' for annotation {}",
                                annot.maxo_label(), name, annot)));
                        } else {
                            maxo_id_set.insert(maxo_id.to_string()); // everything OK with this line
                        }
                    },
                    None => {
                         qc_results.push(QcReportEntry::error("TermCreation error", format!("Could not identify MAxO id '{maxo_id} for annotation {annot}'")));
                    },
                }
            } else {
                qc_results.push(QcReportEntry::error("TermCreation error", format!("Could not identify MAxO id '{maxo_id} for annotation {annot}'")));
            }
        }
        qc_results.push(QcReportEntry::info("MAxO Counts", format!("Total of {} valid and {} invalid MAxO terms found in MAxO diagnostic annotations", maxo_id_set.len(), qc_results.len())));

        qc_results
    }




    fn check_hpo_terms(&self, annotation_list: &Vec<MaxoAnnotation>) -> Vec<QcReportEntry> {
        let mut qc_results: Vec<QcReportEntry> = Vec::new();
        let mut correct_hp = 0 as usize;
        for annot in annotation_list {
            let hpo_id = annot.hpo_id();
            let term_id = TermId::from_str(hpo_id);
            if let Ok(tid) = term_id {
                match self.hpo.term_by_id(&tid) {
                    Some(term) => {
                        let name = term.name();
                        if name != annot.hpo_label() {
                            qc_results.push(QcReportEntry::error(
                                format!("Unexpected label for {}", hpo_id), 
                                format!("Got '{}' but should have '{}' for annotation {}",
                                annot.hpo_label(), name, annot)));
                        } else {
                            correct_hp += 1;
                        }
                    },
                    None => {
                        qc_results.push(QcReportEntry::error("TermCreation error", format!("Could not create TermId from '{hpo_id}' for {annot}")));
                    },
                }
            } else {
                 qc_results.push(QcReportEntry::error("TermID error", format!("Could not identify HPO id '{hpo_id}' for {annot}")));
            }
        }
        let n_invalid = qc_results.len();
        qc_results.push(QcReportEntry::info("Counts", format!("Total of {} valid and {} invalid HPO terms found in MAxO diagnostic annotations", correct_hp, n_invalid)));

        qc_results
    }


    pub fn check_relations(&self, annotation_list: &Vec<MaxoAnnotation>) -> QcReportEntry {
        let mut n_observed = 0;
        let mut n_prenatal = 0;
        for annot in annotation_list {
            if annot.is_prenatal() {
                n_prenatal += 1;
            } else {
                n_observed += 1;
            }
        };
        QcReportEntry::info("Relations", format!("Observable: {}; prenatal: {}", n_observed, n_prenatal))
        
    }


    pub fn do_qc(&self, annotation_list: &Vec<MaxoAnnotation>) -> Vec<QcReportEntry> {
        let mut qc_results: Vec<QcReportEntry> = Vec::new();
        qc_results.push(QcReportEntry::from_count("Total diagnostic MAxO annotations", annotation_list.len()));
        qc_results.push(QcReportEntry::from_count("Total HPO terms", count_terms(&self.hpo, "HP")));
        qc_results.push(QcReportEntry::from_count("Total MAxO terms", count_terms(&self.maxo, "MAXO")));
        qc_results.extend(self.check_hpo_terms(annotation_list));
        qc_results.extend(self.check_maxo_terms(annotation_list));
        qc_results.push(self.check_relations(annotation_list));

        qc_results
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