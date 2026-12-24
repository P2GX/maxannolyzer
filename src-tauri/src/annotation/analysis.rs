//! Summary statistics of the annotations, for the Analysis page

use std::collections::{BTreeMap, HashMap, HashSet};

use ontolius::common::hpo::PHENOTYPIC_ABNORMALITY;
use ontolius::ontology::{csr::FullCsrOntology, TaxonomyWalk, OntologyTerms};
use ontolius::term::MinimalTerm;
use ontolius::TermId;
use serde::Serialize;

use super::maxo_annotation::MaxoAnnotation;

/// One bar: a term and how often it is annotated
#[derive(Serialize)]
pub struct TermCount {
    pub id: String,
    pub label: String,
    pub count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemCount {
    pub id: String,
    pub label: String,
    pub annotations: usize,
    pub annotated_terms: usize,
    pub total_terms: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub n_annotations: usize,
    /// number of different HPO terms with at least one annotation
    pub n_hpo_terms: usize,
    /// number of different HPO terms per MAxO term, largest first
    pub by_maxo: Vec<TermCount>,
    /// annotations per top-level organ system, largest first
    pub by_system: Vec<SystemCount>,
    /// element i = number of HPO terms that have i different MAxO terms
    pub maxo_per_hpo: Vec<usize>,
    /// HPO terms with three or more MAxO terms, largest first
    pub most_annotated_hpo: Vec<TermCount>,
}

fn sort_counts(counts: &mut [TermCount]) {
    counts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
}

pub fn analyze(annotations: &[MaxoAnnotation], hpo: &FullCsrOntology) -> Analysis {
    let mut maxo: HashMap<&str, (&str, HashSet<TermId>)> = HashMap::new();
    let mut per_term: BTreeMap<TermId, HashSet<&str>> = BTreeMap::new();
    let mut rows_per_term: HashMap<TermId, usize> = HashMap::new();
    for annot in annotations {
        let id = annot.get_hpo_term_id();
        // resolve outdated (alternate) ids to the current one
        let id = hpo.primary_term_id(&id).cloned().unwrap_or(id);
        maxo.entry(annot.maxo_id())
            .or_insert_with(|| (annot.maxo_label(), HashSet::new()))
            .1
            .insert(id.clone());
        per_term.entry(id.clone()).or_default().insert(annot.maxo_id());
        *rows_per_term.entry(id).or_default() += 1;
    }

    let mut by_maxo: Vec<TermCount> = maxo
        .into_iter()
        .map(|(id, (label, terms))| TermCount { id: id.to_string(), label: label.to_string(), count: terms.len() })
        .collect();
    sort_counts(&mut by_maxo);

    // a term with several parents counts towards each of its organ systems
    let mut by_system = Vec::new();
    for system in hpo.iter_child_ids(&PHENOTYPIC_ABNORMALITY) {
        let Some(term) = hpo.term_by_id(system) else { continue };
        let mut members: HashSet<&TermId> = hpo.iter_descendant_ids(system).collect();
        members.insert(system);
        by_system.push(SystemCount {
            id: system.to_string(),
            label: term.name().to_string(),
            annotations: members.iter().filter_map(|t| rows_per_term.get(*t)).sum(),
            annotated_terms: members.iter().filter(|t| rows_per_term.contains_key(**t)).count(),
            total_terms: members.len(),
        });
    }
    by_system.sort_by(|a, b| b.annotations.cmp(&a.annotations).then_with(|| a.label.cmp(&b.label)));

    let mut maxo_per_hpo = vec![0; 1];
    for term in hpo.iter_descendant_ids(&PHENOTYPIC_ABNORMALITY) {
        if !per_term.contains_key(term) {
            maxo_per_hpo[0] += 1;
        }
    }
    let mut most_annotated_hpo = Vec::new();
    for (id, terms) in &per_term {
        let n = terms.len();
        if maxo_per_hpo.len() <= n {
            maxo_per_hpo.resize(n + 1, 0);
        }
        maxo_per_hpo[n] += 1;
        if n >= 3 {
            let label = hpo.term_by_id(id).map(|t| t.name().to_string()).unwrap_or_default();
            most_annotated_hpo.push(TermCount { id: id.to_string(), label, count: n });
        }
    }
    sort_counts(&mut most_annotated_hpo);

    Analysis { n_annotations: annotations.len(), n_hpo_terms: per_term.len(), by_maxo, by_system, maxo_per_hpo, most_annotated_hpo }
}
