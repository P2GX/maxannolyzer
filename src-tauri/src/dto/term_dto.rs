use ontolius::{TermId};


#[derive(Clone)]
pub struct TermDto {
    primary_tid: TermId,
    label: String
}

impl TermDto {
    pub fn new(tid: &TermId, label: &str) -> Self {
        Self { primary_tid: tid.clone(), label: label.to_string() }
    }


    /// From a string such as "HP:0034930 - Digestive system neoplasm"
    pub fn from_string(hpo_string: String) -> Result<TermDto, String> {
        let hpo_parts: Vec<&str> = hpo_string.splitn(2, '-').map(|s| s.trim()).collect();
        if hpo_parts.len() != 2 {
            return Err(format!("Malformed HPO string: '{hpo_string}'"));
        }
        let tid = hpo_parts[0].parse().map_err(|_| format!("Could not parse {hpo_string}"))?;
        Ok(Self { primary_tid:tid, label: hpo_parts[1].to_string() })
    }

    pub fn same_id(&self, tid: TermId) -> bool {
        tid == self.primary_tid
    }

    pub fn tid(&self) -> String {
        self.primary_tid.to_string()
    }

    pub fn primary_id(&self) -> &TermId {
        &self.primary_tid
    }

    pub fn label(&self) -> String {
        self.label.clone()
    }

}