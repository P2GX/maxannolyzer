//! Queues of HPO terms whose annotations should be looked at again

use std::collections::{BTreeMap, HashSet};

use ontolius::ontology::{csr::FullCsrOntology, OntologyTerms, TaxonomyWalk};
use ontolius::term::Term;
use ontolius::TermId;
use serde::{Deserialize, Serialize};

use super::maxo_annotation::MaxoAnnotation;

/// The root of MAxO, "medical action": says that there was no suitable term
const MEDICAL_ACTION: &str = "MAXO:0000001";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum QueueKind {
    MedicalAction,
    NotDiagnostic,
    SpecialistOnly,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewItem {
    pub hpo_id: String,
    pub hpo_label: String,
    pub definition: Option<String>,
    /// the annotations that put the term into the queue
    pub flagged: Vec<MaxoAnnotation>,
    /// the other annotations of the same term, for context
    pub others: Vec<MaxoAnnotation>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewQueue {
    pub n_medical_action: usize,
    pub n_not_diagnostic: usize,
    pub n_specialist_only: usize,
    /// the terms in the requested queue, by label
    pub items: Vec<ReviewItem>,
}

pub fn review_queue(
    annotations: &[MaxoAnnotation],
    hpo: &FullCsrOntology,
    maxo: &FullCsrOntology,
    kind: QueueKind,
) -> ReviewQueue {
    let diagnostic: HashSet<String> = "MAXO:0000003"
        .parse::<TermId>()
        .map(|root| maxo.iter_descendant_ids(&root).map(|t| t.to_string()).collect())
        .unwrap_or_default();

    let mut per_hpo: BTreeMap<&str, Vec<&MaxoAnnotation>> = BTreeMap::new();
    for annot in annotations {
        per_hpo.entry(annot.hpo_id()).or_default().push(annot);
    }

    let is_not_diagnostic = |a: &MaxoAnnotation| a.maxo_id() != MEDICAL_ACTION && !diagnostic.contains(a.maxo_id());
    let is_evaluation = |a: &MaxoAnnotation| a.maxo_label().ends_with("evaluation");

    let (mut n_medical_action, mut n_not_diagnostic, mut n_specialist_only) = (0, 0, 0);
    let mut items = Vec::new();
    for (hpo_id, annots) in per_hpo {
        let medical_action = annots.iter().any(|a| a.maxo_id() == MEDICAL_ACTION);
        let not_diagnostic = annots.iter().any(|a| is_not_diagnostic(a));
        let specialist_only = annots.iter().all(|a| is_evaluation(a));
        n_medical_action += medical_action as usize;
        n_not_diagnostic += not_diagnostic as usize;
        n_specialist_only += specialist_only as usize;

        let wanted = match kind {
            QueueKind::MedicalAction => medical_action,
            QueueKind::NotDiagnostic => not_diagnostic,
            QueueKind::SpecialistOnly => specialist_only,
        };
        if !wanted {
            continue;
        }
        let (flagged, others): (Vec<&MaxoAnnotation>, Vec<&MaxoAnnotation>) =
            annots.iter().copied().partition(|a| match kind {
                QueueKind::MedicalAction => a.maxo_id() == MEDICAL_ACTION,
                QueueKind::NotDiagnostic => is_not_diagnostic(a),
                QueueKind::SpecialistOnly => true,
            });
        let definition = hpo_id
            .parse::<TermId>()
            .ok()
            .and_then(|tid| hpo.term_by_id(&tid))
            .and_then(|term| term.definition().map(|d| d.val.clone()));
        items.push(ReviewItem {
            hpo_id: hpo_id.to_string(),
            hpo_label: annots[0].hpo_label().to_string(),
            definition,
            flagged: flagged.into_iter().cloned().collect(),
            others: others.into_iter().cloned().collect(),
        });
    }
    items.sort_by(|a, b| a.hpo_label.cmp(&b.hpo_label));
    ReviewQueue { n_medical_action, n_not_diagnostic, n_specialist_only, items }
}
