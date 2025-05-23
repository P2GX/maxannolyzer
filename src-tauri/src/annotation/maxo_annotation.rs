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

use ontolius::term::{simple::SimpleMinimalTerm, Term};
use serde::Serialize;



pub struct MaxoAnnotation {
    hpo_term: SimpleMinimalTerm,
    maxo_term: SimpleMinimalTerm,
    relation: String, // todo -- make enum
    creator_id: String // todo, consider class to wrap ORCID
}