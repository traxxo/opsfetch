use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "opsfetch", version, about = "GitOps fetch — neofetch for homelab repos")]
pub struct Cli {
    /// Technology to inspect (kubernetes/k8s, terraform/tf, ansible,
    /// github-actions/gha, docker, gitops/flux/argocd/argo, git).
    /// Omit for full scan.
    #[arg(index = 1, value_name = "TECH")]
    pub tech: Option<String>,

    /// Path to the repository root (defaults to current directory)
    #[arg(short, long, default_value = ".", global = true)]
    pub path: PathBuf,

    /// Skip Kubernetes cluster check
    #[arg(long, default_value_t = false, global = true)]
    pub no_k8s: bool,

    /// Output plain text without ANSI colors
    #[arg(long, default_value_t = false, global = true)]
    pub no_color: bool,

    /// Compact single-column layout (no ASCII logo)
    #[arg(long, default_value_t = false, global = true)]
    pub minimal: bool,

    /// Output a single JSON object and exit
    #[arg(long, default_value_t = false, global = true)]
    pub json: bool,

    /// Watch mode: re-scan and refresh on an interval
    #[arg(long, default_value_t = false, global = true)]
    pub watch: bool,

    /// Refresh interval for --watch in seconds [default: 5]
    #[arg(long, default_value_t = 5, global = true)]
    pub interval: u64,
}
