//! Finds annotations whose term id or label is out of date with respect to hp.json and maxo.json
//!
//! The obographs file is read directly, because we need what it says about obsolete terms.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;
use serde_json::Value;

use super::maxo_annotation::MaxoAnnotation;

const REPLACED_BY: &str = "http://purl.obolibrary.org/obo/IAO_0100001";
const CONSIDER: &str = "http://www.geneontology.org/formats/oboInOwl#consider";
const ALTERNATIVE_ID: &str = "http://www.geneontology.org/formats/oboInOwl#hasAlternativeId";

#[derive(Default)]
struct Node {
    label: String,
    obsolete: bool,
    replaced_by: Option<String>,
    consider: Vec<String>,
}

/// What one ontology file says about its term ids
#[derive(Default)]
pub struct TermIndex {
    nodes: HashMap<String, Node>,
    /// alternative (merged) id to current id
    alternative: HashMap<String, String>,
}

/// What to do about a term id that is used in the annotations
#[derive(Debug, PartialEq)]
pub enum Status {
    Current,
    Update { id: String, label: String },
    /// obsolete without a replacement; the ontology may suggest terms to consider
    Obsolete { consider: Vec<String> },
    Unknown,
}

/// "http://purl.obolibrary.org/obo/HP_0000001" and "HP:0000001" both become "HP:0000001"
fn curie(id: &str) -> String {
    id.rsplit('/').next().unwrap_or(id).replacen('_', ":", 1)
}

impl TermIndex {
    pub fn from_json(json: &str, prefix: &str) -> Result<Self, String> {
        let document: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let nodes = document["graphs"][0]["nodes"].as_array()
            .ok_or_else(|| "No terms found in the ontology file".to_string())?;
        let mut index = TermIndex::default();
        for node in nodes {
            let Some(id) = node["id"].as_str().map(curie) else { continue };
            if !id.starts_with(prefix) {
                continue;
            }
            let mut entry = Node {
                label: node["lbl"].as_str().unwrap_or_default().to_string(),
                obsolete: node["meta"]["deprecated"].as_bool().unwrap_or(false),
                ..Node::default()
            };
            for property in node["meta"]["basicPropertyValues"].as_array().into_iter().flatten() {
                let Some(value) = property["val"].as_str() else { continue };
                match property["pred"].as_str() {
                    Some(REPLACED_BY) => entry.replaced_by = Some(curie(value)),
                    Some(CONSIDER) => entry.consider.push(curie(value)),
                    Some(ALTERNATIVE_ID) => { index.alternative.insert(curie(value), id.clone()); }
                    _ => {}
                }
            }
            index.nodes.insert(id, entry);
        }
        Ok(index)
    }

    pub fn status(&self, id: &str, label: &str) -> Status {
        // follow merged and replaced ids until we reach a current term
        let mut current = id.to_string();
        for _ in 0..10 {
            match self.nodes.get(&current) {
                Some(node) if !node.obsolete => {
                    return if current == id && node.label == label {
                        Status::Current
                    } else {
                        Status::Update { id: current, label: node.label.clone() }
                    };
                }
                found => {
                    let next = found.and_then(|n| n.replaced_by.clone())
                        .or_else(|| self.alternative.get(&current).cloned());
                    match (next, found) {
                        (Some(next), _) => current = next,
                        (None, Some(node)) => return Status::Obsolete { consider: self.describe(&node.consider) },
                        (None, None) => return Status::Unknown,
                    }
                }
            }
        }
        Status::Unknown
    }

    fn describe(&self, ids: &[String]) -> Vec<String> {
        ids.iter()
            .map(|id| match self.nodes.get(id) {
                Some(node) => format!("{id} {}", node.label),
                None => id.clone(),
            })
            .collect()
    }
}

/// One term that needs attention, and how many annotations use it
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermChange {
    pub ontology: &'static str,
    /// "label", "id", "obsolete" or "unknown"
    pub kind: &'static str,
    pub old_id: String,
    pub old_label: String,
    pub new_id: Option<String>,
    pub new_label: Option<String>,
    pub consider: Vec<String>,
    pub n_annotations: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateReport {
    pub n_annotations: usize,
    pub changes: Vec<TermChange>,
    /// rows that will become identical to another row and be dropped
    pub n_merged: usize,
}

fn add_change(
    changes: &mut BTreeMap<(&'static str, String, String), TermChange>,
    ontology: &'static str,
    index: &TermIndex,
    old_id: &str,
    old_label: &str,
) {
    let (kind, new_id, new_label, consider) = match index.status(old_id, old_label) {
        Status::Current => return,
        Status::Update { id, label } => {
            (if id == old_id { "label" } else { "id" }, Some(id), Some(label), vec![])
        }
        Status::Obsolete { consider } => ("obsolete", None, None, consider),
        Status::Unknown => ("unknown", None, None, vec![]),
    };
    changes
        .entry((ontology, old_id.to_string(), old_label.to_string()))
        .or_insert_with(|| TermChange {
            ontology,
            kind,
            old_id: old_id.to_string(),
            old_label: old_label.to_string(),
            new_id,
            new_label,
            consider,
            n_annotations: 0,
        })
        .n_annotations += 1;
}

/// The annotation as it should read now; terms without a replacement stay as they are
pub fn updated(annotation: &MaxoAnnotation, hpo: &TermIndex, maxo: &TermIndex) -> MaxoAnnotation {
    let mut result = annotation.clone();
    if let Status::Update { id, label } = hpo.status(annotation.hpo_id(), annotation.hpo_label()) {
        result.set_hpo(id, label);
    }
    if let Status::Update { id, label } = maxo.status(annotation.maxo_id(), annotation.maxo_label()) {
        result.set_maxo(id, label);
    }
    result
}

pub fn report(annotations: &[MaxoAnnotation], hpo: &TermIndex, maxo: &TermIndex) -> UpdateReport {
    let mut changes = BTreeMap::new();
    let mut result = std::collections::HashSet::new();
    for annotation in annotations {
        add_change(&mut changes, "HPO", hpo, annotation.hpo_id(), annotation.hpo_label());
        add_change(&mut changes, "MAxO", maxo, annotation.maxo_id(), annotation.maxo_label());
        result.insert(updated(annotation, hpo, maxo));
    }
    UpdateReport {
        n_annotations: annotations.len(),
        changes: changes.into_values().collect(),
        n_merged: annotations.len() - result.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: &str = r#"{"graphs":[{"nodes":[
        {"id":"http://purl.obolibrary.org/obo/HP_0000001","lbl":"New name","meta":{"basicPropertyValues":[
            {"pred":"http://www.geneontology.org/formats/oboInOwl#hasAlternativeId","val":"HP:0000002"}]}},
        {"id":"http://purl.obolibrary.org/obo/HP_0000003","lbl":"obsolete Replaced","meta":{"deprecated":true,"basicPropertyValues":[
            {"pred":"http://purl.obolibrary.org/obo/IAO_0100001","val":"http://purl.obolibrary.org/obo/HP_0000001"}]}},
        {"id":"http://purl.obolibrary.org/obo/HP_0000004","lbl":"obsolete Gone","meta":{"deprecated":true,"basicPropertyValues":[
            {"pred":"http://www.geneontology.org/formats/oboInOwl#consider","val":"HP:0000001"}]}}
    ]}]}"#;

    #[test]
    fn test_status() -> Result<(), String> {
        let index = TermIndex::from_json(JSON, "HP:")?;
        let new = Status::Update { id: "HP:0000001".into(), label: "New name".into() };
        assert_eq!(index.status("HP:0000001", "New name"), Status::Current);
        assert_eq!(index.status("HP:0000001", "Old name"), new);
        assert_eq!(index.status("HP:0000002", "Merged"), new);
        assert_eq!(index.status("HP:0000003", "Replaced"), new);
        assert_eq!(index.status("HP:0000004", "Gone"),
            Status::Obsolete { consider: vec!["HP:0000001 New name".into()] });
        assert_eq!(index.status("HP:9999999", "?"), Status::Unknown);
        Ok(())
    }

    #[test]
    fn test_merged_rows_are_counted() -> Result<(), String> {
        let hpo = TermIndex::from_json(JSON, "HP:")?;
        let maxo = TermIndex::default();
        let row = |id: &str, label: &str| MaxoAnnotation::from_row(&format!(
            "{id}\t{label}\tis_observable_through\tMAXO:1\tx\tORCID:0"));
        let report = report(&[row("HP:0000001", "New name")?, row("HP:0000002", "Merged")?], &hpo, &maxo);
        assert_eq!(report.n_merged, 1);
        Ok(())
    }
}
