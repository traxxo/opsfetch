pub mod repo;

use serde::Serialize;
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct GitInfo {
    pub branch:               Option<String>,
    pub last_commit_relative: Option<String>,
    pub repo_size_kb:         Option<u64>,
    pub commit_count:         Option<u64>,
}

pub fn collect(root: &Path) -> GitInfo {
    repo::collect(root)
}
