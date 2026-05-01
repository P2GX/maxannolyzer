use std::fmt;

use serde::{Deserialize, Serialize};



#[derive(Clone, Debug, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MaxoRelation {
    Observable,
    PrenatallyObservable
}


impl MaxoRelation {
    pub fn from_string(s: &str) -> Result<Self, String> {
        match s {
            "is_observable_through" => Ok(MaxoRelation::Observable),
            "is_prenatally_observable_through" => Ok(MaxoRelation::PrenatallyObservable),
            _ => Err(format!("did not recognize relation '{s}'")),
        }
    }

    pub fn to_str(&self) -> &str {
        match &self {
            MaxoRelation::Observable => "is_observable_through",
            MaxoRelation::PrenatallyObservable => "is_prenatally_observable_through" ,
        }
    }
}


impl fmt::Display for MaxoRelation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            MaxoRelation::Observable => "is_observable_through",
            MaxoRelation::PrenatallyObservable => "is_prenatally_observable_through",
        };
        write!(f, "{}", s)
    }
}



// Implement ordering traits to define sorting order
impl PartialOrd for MaxoRelation {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for MaxoRelation {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Define the order you want, for example:
        // Observable < PrenatallyObservable
        match (self, other) {
            (MaxoRelation::Observable, MaxoRelation::Observable) => std::cmp::Ordering::Equal,
            (MaxoRelation::Observable, MaxoRelation::PrenatallyObservable) => std::cmp::Ordering::Less,
            (MaxoRelation::PrenatallyObservable, MaxoRelation::Observable) => std::cmp::Ordering::Greater,
            (MaxoRelation::PrenatallyObservable, MaxoRelation::PrenatallyObservable) => std::cmp::Ordering::Equal,
        }
    }
}


