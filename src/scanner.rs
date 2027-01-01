use serde::Serialize;
use std::path::Path;
use std::time::Duration;

use crate::{
    cicd::CicdInfo,
    config::Cli,
    config_file::SectionConfig,
    container::ContainerInfo,
    git::GitInfo,
    gitops::GitOpsInfo,
    iac::{AnsibleInfo, IacInfo, TerraformInfo},
    k8s::{K8sInfo, K8sManifestInfo},
    loc::LocInfo,
    os::{pc::PcInfo, OsInfo},
    repo::RepoInfo,
};

const CLUSTER_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Default, Serialize)]
pub struct ScanResult {
    /// Live cluster state, only with --live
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

impl ScanResult {
    /// Whether there is anything of an ops stack. Scripts and plain YAML alone are none.
    pub fn has_ops(&self) -> bool {
        self.k8s.is_some()
            || !self.k8s_manifests.resource_counts.is_empty()
            || self.iac.terraform.is_some()
            || self.iac.ansible.is_some()
            || !self.cicd.workflows.is_empty()
            || self.container.dockerfile_count > 0
            || self.container.has_compose
            || self.gitops.flux.is_some()
            || self.gitops.argocd.is_some()
            || !self.gitops.helm_charts.is_empty()
    }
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
    Os(Box<OsInfo>),
    Pc(Box<PcInfo>),
    Repo(Option<Box<RepoInfo>>),
}

pub async fn scan_k8s(cli: &Cli) -> FocusedResult {
    FocusedResult::K8s(run_if(true, &cli.path, crate::k8s::collect_manifests).await)
}

pub async fn scan_ansible(cli: &Cli) -> FocusedResult {
    FocusedResult::Ansible(run_if(true, &cli.path, crate::iac::ansible::collect).await)
}

pub async fn scan_gitops(cli: &Cli) -> FocusedResult {
    FocusedResult::GitOps(run_if(true, &cli.path, crate::gitops::collect).await)
}

pub async fn scan_github_actions(cli: &Cli) -> FocusedResult {
    FocusedResult::GithubActions(run_if(true, &cli.path, crate::cicd::collect).await)
}

pub async fn scan_terraform(cli: &Cli) -> FocusedResult {
    FocusedResult::Terraform(run_if(true, &cli.path, crate::iac::terraform::collect).await)
}

pub async fn scan_docker(cli: &Cli) -> FocusedResult {
    FocusedResult::Docker(run_if(true, &cli.path, crate::container::collect).await)
}

pub async fn scan_git(cli: &Cli) -> FocusedResult {
    FocusedResult::Git(run_if(true, &cli.path, crate::git::collect).await)
}

pub async fn scan_repo(cli: &Cli) -> FocusedResult {
    FocusedResult::Repo(run_if(true, &cli.path, crate::repo::collect).await.map(Box::new))
}

pub async fn scan_os() -> FocusedResult {
    FocusedResult::Os(Box::new(tokio::task::spawn_blocking(crate::os::collect).await.unwrap_or_default()))
}

pub async fn scan_pc() -> FocusedResult {
    FocusedResult::Pc(Box::new(tokio::task::spawn_blocking(crate::os::pc::collect).await.unwrap_or_default()))
}

/// Run a file collector on a blocking thread, or return the empty result if its section is off.
async fn run_if<T, F>(enabled: bool, root: &Path, collect: F) -> T
where
    T: Default + Send + 'static,
    F: FnOnce(&Path) -> T + Send + 'static,
{
    if !enabled {
        return T::default();
    }
    let root = root.to_path_buf();
    tokio::task::spawn_blocking(move || collect(&root)).await.unwrap_or_default()
}

/// Ask the cluster. A problem is reported and leaves the section out.
async fn scan_cluster() -> Option<K8sInfo> {
    match tokio::time::timeout(CLUSTER_TIMEOUT, crate::k8s::collect()).await {
        Ok(Ok(info)) => Some(info),
        Ok(Err(e))   => { eprintln!("opsfetch: cannot read the cluster: {e:#}"); None }
        Err(_)       => { eprintln!("opsfetch: the cluster did not answer in {}s", CLUSTER_TIMEOUT.as_secs()); None }
    }
}

pub async fn run_all_scans(cli: &Cli, sections: &SectionConfig) -> ScanResult {
    let start = std::time::Instant::now();
    let root  = cli.path.as_path();
    let live  = cli.live && !cli.no_k8s;

    let (k8s, k8s_manifests, iac, cicd, container, git, gitops, loc) = tokio::join!(
        async { if live { scan_cluster().await } else { None } },
        run_if(sections.kubernetes, root, crate::k8s::collect_manifests),
        run_if(sections.iac,        root, crate::iac::collect),
        run_if(sections.cicd,       root, crate::cicd::collect),
        run_if(sections.containers, root, crate::container::collect),
        run_if(true,                root, crate::git::collect),
        run_if(sections.gitops,     root, crate::gitops::collect),
        run_if(sections.loc,        root, crate::loc::collect),
    );

    ScanResult {
        k8s, k8s_manifests, iac, cicd, container, git, gitops, loc,
        scan_ms: start.elapsed().as_millis() as u64,
    }
}
