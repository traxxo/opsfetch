pub mod terraform;
pub mod ansible;

use serde::Serialize;
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct IacInfo {
    pub terraform: Option<TerraformInfo>,
    pub ansible: Option<AnsibleInfo>,
}

#[derive(Debug, Default, Serialize)]
pub struct TerraformInfo {
    pub tf_file_count: usize,
    pub providers:     Vec<String>,
    pub module_count:  usize,
}

#[derive(Debug, Default, Serialize)]
pub struct AnsibleInfo {
    pub role_count:      usize,
    pub playbook_count:  usize,
    pub role_names:      Vec<String>,
    pub playbook_paths:  Vec<String>,
    pub has_cfg:         bool,
    pub task_file_count: usize,
}

pub fn collect(root: &Path) -> IacInfo {
    IacInfo {
        terraform: terraform::collect(root),
        ansible:   ansible::collect(root),
    }
}
