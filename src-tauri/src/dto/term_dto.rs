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
}