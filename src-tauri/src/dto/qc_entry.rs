use std::fmt::Display;

use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QcReportEntry {
    pub item: String,   
    pub message: String,
    pub is_error: bool
}


impl QcReportEntry {
    pub fn info(itm:  impl Into<String>, msg: impl Into<String>) -> Self {
        Self { item: itm.into(), message: msg.into(), is_error: false }
    }

    pub fn from_count(itm:  impl Into<String>, c: impl  Display) -> Self {
        Self { item: itm.into(), message: format!("{}", c), is_error: false }
    }

    pub fn error(itm:  impl Into<String>, msg: impl Into<String>) -> Self {
        Self { item: itm.into(), message: msg.into(), is_error: true }
    }
}