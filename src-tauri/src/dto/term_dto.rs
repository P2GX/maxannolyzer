use ontolius::TermId;

#[derive(Clone)]
pub struct TermDto {
    pub primary_tid: String,
    pub label: String
}

impl TermDto {
    pub fn new(tid: &TermId, label: &str) -> Self {
        Self { primary_tid: tid.to_string(), label: label.to_string() }
    }


    /// From a string such as HP:0034930 - Digestive system neoplasm
    pub fn from_string(hpo_string: String) -> Result<TermDto, String> {
        let hpo_parts: Vec<&str> = hpo_string.splitn(2, '-').map(|s| s.trim()).collect();
        if hpo_parts.len() != 2 {
            return Err(format!("Malformed HPO string: '{hpo_string}'"));
        }
        Ok(Self { primary_tid: hpo_parts[0].to_string(), label: hpo_parts[1].to_string() })
    }
}