use std::fmt;



#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum MaxoRelation {
    Observable,
    PrenatallyObservable
}


impl MaxoRelation {
 pub fn from_string(s: &str) -> Result<Self, String> {
    println!("Maxo relation from string {s}");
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


