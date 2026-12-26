//! How many HPO terms are annotated to each diagnostic MAxO term

use std::collections::{HashMap, HashSet};

use ontolius::ontology::{csr::FullCsrOntology, OntologyTerms, TaxonomyWalk};
use ontolius::term::{MinimalTerm, Synonymous, Term};
use ontolius::TermId;
use serde::Serialize;

use super::maxo_annotation::MaxoAnnotation;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaxoCoverage {
    pub id: String,
    pub label: String,
    /// number of different HPO terms annotated with this term itself
    pub direct: usize,
    /// number of different HPO terms annotated with this term or any of its subterms
    pub with_subterms: usize,
}

/// One entry for every current diagnostic procedure, including those without annotations
pub fn coverage(annotations: &[MaxoAnnotation], maxo: &FullCsrOntology) -> Vec<MaxoCoverage> {
    let Ok(diagnostic_procedure) = "MAXO:0000003".parse::<TermId>() else {
        return vec![];
    };
    let mut by_maxo: HashMap<TermId, HashSet<&str>> = HashMap::new();
    for annot in annotations {
        if let Ok(tid) = annot.maxo_id().parse::<TermId>() {
            by_maxo.entry(tid).or_default().insert(annot.hpo_id());
        }
    }

    let mut rows = Vec::new();
    for tid in maxo.iter_descendant_ids(&diagnostic_procedure) {
        let Some(term) = maxo.term_by_id(tid) else { continue };
        if term.name().starts_with("obsolete") {
            continue;
        }
        let mut hpo_terms: HashSet<&str> = by_maxo.get(tid).cloned().unwrap_or_default();
        let direct = hpo_terms.len();
        for sub in maxo.iter_descendant_ids(tid) {
            if let Some(terms) = by_maxo.get(sub) {
                hpo_terms.extend(terms.iter().copied());
            }
        }
        rows.push(MaxoCoverage {
            id: tid.to_string(),
            label: term.name().to_string(),
            direct,
            with_subterms: hpo_terms.len(),
        });
    }
    rows
}

/// What a diagnostic term means and which terms are directly above and below it
#[derive(Serialize)]
pub struct MaxoContext {
    pub definition: Option<String>,
    pub synonyms: Vec<String>,
    pub parents: Vec<MaxoCoverage>,
    pub children: Vec<MaxoCoverage>,
}

pub fn context(annotations: &[MaxoAnnotation], maxo: &FullCsrOntology, tid: &TermId) -> Option<MaxoContext> {
    let term = maxo.term_by_id(tid)?;
    let mut rows: HashMap<String, MaxoCoverage> = coverage(annotations, maxo)
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    // only current diagnostic terms have a row, so other parents and children drop out
    let mut pick = |ids: Vec<&TermId>| {
        let mut picked: Vec<MaxoCoverage> = ids.iter().filter_map(|id| rows.remove(&id.to_string())).collect();
        picked.sort_by(|a, b| a.label.cmp(&b.label));
        picked
    };
    let parents = pick(maxo.iter_parent_ids(tid).collect());
    let children = pick(maxo.iter_child_ids(tid).collect());
    Some(MaxoContext {
        definition: term.definition().map(|d| d.val.clone()),
        synonyms: term.synonyms().iter().map(|s| s.name.clone()).collect(),
        parents,
        children,
    })
}
