use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CheckRequest {
    pub org_name: String,
    pub scope: Option<String>,
    pub results: Vec<ControlResult>,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct ControlResult {
    pub id: String,
    pub status: Status,
}

#[derive(Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Compliant,
    #[serde(rename = "non-compliant")]
    NonCompliant,
    #[serde(rename = "na")]
    Na,
}
