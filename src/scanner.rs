use serde::Serialize;
use std::sync::Arc;

use crate::{
    cicd::CicdInfo,
    config::Cli,
    container::ContainerInfo,
    git::GitInfo,
    gitops::GitOpsInfo,
    iac::{AnsibleInfo, IacInfo, TerraformInfo},
    k8s::{K8sInfo, K8sManifestInfo},
    loc::LocInfo,
};

#[derive(Debug, Default, Serialize)]
pub struct ScanResult {
    pub k8s:       Option<K8sInfo>,
    pub k8s_manifests: K8sManifestInfo,
    pub iac:       IacInfo,
    pub cicd:      CicdInfo,
    pub container: ContainerInfo,
    pub git:       GitInfo,
    pub gitops:    GitOpsInfo,
    pub loc:       LocInfo,
    /// Wall-clock milliseconds for the entire scan
    pub scan_ms:   u64,
}

/// Result type for focused single-technology scans.
#[derive(Debug, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum FocusedResult {
    K8s(K8sManifestInfo),
    Ansible(Option<AnsibleInfo>),
    GitOps(GitOpsInfo),
    GithubActions(CicdInfo),
    Terraform(Option<TerraformInfo>),
    Docker(ContainerInfo),
    Git(GitInfo),
}

pub async fn scan_k8s(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::k8s::collect_manifests(&path))
        .await
        .unwrap_or_default();
    FocusedResult::K8s(info)
}

pub async fn scan_ansible(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::iac::ansible::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::Ansible(info)
}

pub async fn scan_gitops(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::gitops::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::GitOps(info)
}

pub async fn scan_github_actions(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::cicd::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::GithubActions(info)
}

pub async fn scan_terraform(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::iac::terraform::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::Terraform(info)
}

pub async fn scan_docker(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::container::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::Docker(info)
}

pub async fn scan_git(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::git::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::Git(info)
}

pub async fn run_all_scans(cli: &Cli) -> ScanResult {
    let start = std::time::Instant::now();
    let path  = Arc::new(cli.path.clone());

    let k8s_handle = if !cli.no_k8s {
        Some(tokio::spawn(crate::k8s::collect()))
    } else {
        None
    };

    let p = Arc::clone(&path);
    let iac_h = tokio::task::spawn_blocking(move || crate::iac::collect(&p));

    let p = Arc::clone(&path);
    let cicd_h = tokio::task::spawn_blocking(move || crate::cicd::collect(&p));

    let p = Arc::clone(&path);
    let ctr_h = tokio::task::spawn_blocking(move || crate::container::collect(&p));

    let p = Arc::clone(&path);
    let git_h = tokio::task::spawn_blocking(move || crate::git::collect(&p));

    let p = Arc::clone(&path);
    let gitops_h = tokio::task::spawn_blocking(move || crate::gitops::collect(&p));

    let p = Arc::clone(&path);
    let loc_h = tokio::task::spawn_blocking(move || crate::loc::collect(&p));

    let p = Arc::clone(&path);
    let k8s_manifest_h = tokio::task::spawn_blocking(move || crate::k8s::collect_manifests(&p));

    let k8s = if let Some(h) = k8s_handle {
        h.await.ok().and_then(|r| r.ok())
    } else {
        None
    };

    ScanResult {
        k8s,
        k8s_manifests: k8s_manifest_h.await.unwrap_or_default(),
        iac:       iac_h.await.unwrap_or_default(),
        cicd:      cicd_h.await.unwrap_or_default(),
        container: ctr_h.await.unwrap_or_default(),
        git:       git_h.await.unwrap_or_default(),
        gitops:    gitops_h.await.unwrap_or_default(),
        loc:       loc_h.await.unwrap_or_default(),
        scan_ms:   start.elapsed().as_millis() as u64,
    }
}
