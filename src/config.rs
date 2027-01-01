use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "opsfetch", version, about = "neofetch for your system, your repositories and their ops stack")]
pub struct Cli {
    /// What to show: os (this system), pc (its hardware), repo (languages,
    /// authors, license),
    /// or one technology (kubernetes/k8s, terraform/tf, ansible,
    /// github-actions/gha, docker, gitops/flux/argocd/argo, git).
    /// Omit for the ops stack of the repository.
    #[arg(index = 1, value_name = "VIEW")]
    pub tech: Option<String>,

    /// Path to the repository root (defaults to current directory)
    #[arg(short, long, default_value = ".", global = true)]
    pub path: PathBuf,

    /// Also ask the cluster of the current kubeconfig context for its nodes
    /// and problem pods (full scan only)
    #[arg(long, default_value_t = false, global = true)]
    pub live: bool,

    /// Never contact a cluster. This is the default now; kept for old scripts
    #[arg(long, default_value_t = false, global = true, hide = true)]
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
    #[arg(long, default_value_t = false, global = true, conflicts_with = "json")]
    pub watch: bool,

    /// Refresh interval for --watch in seconds
    #[arg(long, default_value_t = 5, global = true, value_name = "SECONDS",
          value_parser = clap::value_parser!(u64).range(1..))]
    pub interval: u64,
}
