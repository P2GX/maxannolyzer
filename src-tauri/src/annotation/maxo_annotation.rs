//! MaxoAnnotation: Represents one line of the "diagnostic" annotations
//! 
//! Format
//! #description: MAxO/HPO curation file: diagnostic observability of HPO terms
//! #version: 2023-06-11
//! hpo_id	hpo_label	predicate_id	maxo_id	maxo_label	creator_id
//! HP:0003784	Type 1 collagen overmodification	is_observable_through	MAXO:0000001	medical action	ORCID:0000-0002-0736-9199
//! HP:0030122	Reduced muscle fiber perlecan	is_observable_through	MAXO:0000387	biopsy of muscle tissue	ORCID:0000-0002-0736-9199
//! Note that in this file, annotating to "medical action" (the root) means that there currently is no
//! MAxO term that corresponds to the given HPO term



use std::{fmt, str::FromStr};
use ontolius::TermId;
use serde::{Deserialize, Serialize};
use crate::dto::term_dto::TermDto;

use super::maxo_relation::MaxoRelation;


/// This structure represents one "diagnostic" annotation
/// i.e., one line from
/// maxo_diagnostic_annotations.tsv
/// at https://github.com/monarch-initiative/maxo-annotations/
/// structure
/// #description: MAxO/HPO curation file: diagnostic observability of HPO terms
/// #version: 2023-06-11
/// hpo_id	hpo_label	predicate_id	maxo_id	maxo_label	creator_id
/// HP:0020075	Leucine crystalluria	is_observable_through	MAXO:0000143	urine cytology examination	ORCID:0000-0002-0736-9199


#[derive(Clone, Debug, Deserialize, Serialize, Hash, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MaxoAnnotation {
    hpo_id: String,
    hpo_label: String,
    relation: MaxoRelation, 
    maxo_id: String,
    maxo_label: String,
    creator_id: String // todo, consider class to wrap ORCID
}


impl MaxoAnnotation {

    pub fn new(tokens: Vec<&str>) -> Result<Self, String> {
        let s = Self {
            hpo_id: tokens[0].to_string(),
            hpo_label: tokens[1].to_string(),
            relation: MaxoRelation::from_string(tokens[2])?,
            maxo_id: tokens[3].to_string(),
            maxo_label: tokens[4].to_string(),
            creator_id: tokens[5].to_string(),
        };
        Ok(s)
    }

    pub fn from_row(row: &String) -> Result<Self, String> {
        let tokens: Vec<&str> = row.split('\t').collect();
        if tokens.len() != 6 {
            return Err(format!("Malformed line with {} fields: {}", tokens.len(), row));
        } else {
            return MaxoAnnotation::new(tokens);
        }
    }

    pub fn from_dto(hpo_dto: TermDto, maxo_dto: TermDto, relation: MaxoRelation, created_by: &str) -> Self {
        Self { 
            hpo_id: hpo_dto.tid(), 
            hpo_label: hpo_dto.label(), 
            relation: relation, 
            maxo_id: maxo_dto.tid(), 
            maxo_label: maxo_dto.label(), 
            creator_id: created_by.to_string()
        }
    }

    
    pub fn to_row(&self) -> Vec<String> {
        let mut items: Vec<String> = Vec::new();
        items.push(self.hpo_id.clone());
        items.push(self.hpo_label.clone());
        items.push(self.relation.to_string());
        items.push(self.maxo_id.clone());
        items.push(self.maxo_label.clone());
        items.push(self.creator_id.clone());
        items
    }

    pub fn get_hpo_term_id(&self) -> TermId {
        let tid = TermId::from_str(&self.hpo_id).unwrap();
        tid
    }

    pub fn set_hpo(&mut self, id: String, label: String) {
        self.hpo_id = id;
        self.hpo_label = label;
    }

    pub fn set_maxo(&mut self, id: String, label: String) {
        self.maxo_id = id;
        self.maxo_label = label;
    }

    pub fn hpo_id(&self) -> &str {
        &self.hpo_id
    }

    pub fn hpo_label(&self) -> &str {
        &self.hpo_label
    }

    pub fn maxo_id(&self) -> &str {
        &self.maxo_id
    }

    pub fn maxo_label(&self) -> &str {
        &self.maxo_label
    }

    pub fn creator_id(&self) -> &str {
        &self.creator_id
    }

    pub fn get_relation(&self) -> MaxoRelation {
        self.relation.clone()
    }

    pub fn is_prenatal(&self) -> bool {
        self.relation == MaxoRelation::PrenatallyObservable
    }
    
}

impl Eq for MaxoAnnotation {}

impl PartialOrd for MaxoAnnotation {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other)) 
    }
}

impl Ord for MaxoAnnotation {
     /// Sort based on HPO id. If we have multiple items for the HPO id, sort based on maxo id, then on the relation
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.hpo_id.cmp(&other.hpo_id)
            .then(self.maxo_id.cmp(&other.maxo_id))
            .then(self.relation.cmp(&other.relation))
    }
}

impl fmt::Display for MaxoAnnotation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}) - {} - {} ({}) [{}]",
            self.hpo_label,
            self.hpo_id,
            self.relation,
            self.maxo_label,
            self.maxo_id,
            self.creator_id
        )
    }
}

// region:    --- Tests

#[cfg(test)]
mod tests {
    type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>; // For tests.

    use super::*;

    #[test]
    fn test_equality() -> Result<()> {
        let bronchiectasis_items = vec!["HP:0002110", "Bronchiectasis", "is_observable_through", "MAXO:0001183", "bronchoscopy", "ORCID:0000-0002-0736-9199"];
         let bronchiectasis_items_2 = vec!["HP:0002110", "Bronchiectasis", "is_observable_through", "MAXO:0001183", "bronchoscopy", "ORCID:0000-0002-0736-9199"];
        let turricephaly_items = vec!["HP:0000262", "Turricephaly", "is_observable_through", "MAXO:0001254", "skull radiograph procedure", "ORCID:0000-0002-0736-9199"];
        let bronchiectasis_1 = MaxoAnnotation::new(bronchiectasis_items);
        let turricephaly = MaxoAnnotation::new(turricephaly_items);
        let bronchiectasis_2 = MaxoAnnotation::new(bronchiectasis_items_2);
        assert_eq!(bronchiectasis_1, bronchiectasis_2);
        assert_ne!(bronchiectasis_1, turricephaly);
        assert_ne!(bronchiectasis_2, turricephaly);
        Ok(())
    }
}

// endregion: --- Tests