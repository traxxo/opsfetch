pub mod github_actions;

use serde::Serialize;
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct CicdInfo {
    pub workflows: Vec<WorkflowInfo>,
}

#[derive(Debug, Serialize)]
pub struct WorkflowInfo {
    pub name: String,
    pub has_codeql: bool,
    pub has_secret_scanning: bool,
}

pub fn collect(root: &Path) -> CicdInfo {
    github_actions::collect(root)
}
