mod art;
mod art_data;
mod config;
mod config_file;
mod display;
mod display_sub;
mod scanner;

mod k8s;
mod iac;
mod cicd;
mod container;
mod git;
mod gitops;
mod loc;
mod manifest;
mod walk;

use clap::Parser;
use config::Cli;
use config_file::SectionConfig;
use display::RenderOpts;
use std::io::{IsTerminal, Write};

#[derive(Debug, Clone, Copy)]
enum TechKind {
    Kubernetes,
    Terraform,
    Ansible,
    GithubActions,
    Docker,
    GitOps,
    Git,
}

fn resolve_tech(s: &str) -> Option<TechKind> {
    match s.to_ascii_lowercase().as_str() {
        "kubernetes" | "k8s"                  => Some(TechKind::Kubernetes),
        "terraform"  | "tf"                   => Some(TechKind::Terraform),
        "ansible"                             => Some(TechKind::Ansible),
        "github-actions" | "gha"              => Some(TechKind::GithubActions),
        "docker"                              => Some(TechKind::Docker),
        "gitops" | "flux" | "argocd" | "argo" => Some(TechKind::GitOps),
        "git"                                 => Some(TechKind::Git),
        _                                     => None,
    }
}

#[tokio::main]
async fn main() {
    let cli      = Cli::parse();
    let file_cfg = config_file::load();

    let kind = cli.tech.as_deref().map(|raw| resolve_tech(raw).unwrap_or_else(|| unknown_tech(raw)));

    if !cli.path.is_dir() {
        eprintln!("opsfetch: {} is not a folder", cli.path.display());
        std::process::exit(1);
    }

    // Build effective render options: CLI flags win, then config file, then defaults
    let no_color = cli.no_color
        || file_cfg.display.no_color
        || std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
        || !std::io::stdout().is_terminal();
    let opts = RenderOpts {
        color:   !no_color,
        minimal: cli.minimal || file_cfg.display.minimal,
        width:   terminal_width(),
    };

    if !cli.watch {
        print_output(&run(kind, &cli, &file_cfg.sections, &opts).await);
        return;
    }
    loop {
        // Scan first, so that the old screen stays until the new one is ready
        let opts   = RenderOpts { width: terminal_width(), ..opts };
        let output = run(kind, &cli, &file_cfg.sections, &opts).await;
        print_output(&format!("\x1b[2J\x1b[H{output}"));
        tokio::time::sleep(std::time::Duration::from_secs(cli.interval)).await;
    }
}

/// Scan once and return the text to print.
async fn run(kind: Option<TechKind>, cli: &Cli, sections: &SectionConfig, opts: &RenderOpts) -> String {
    match kind {
        None => {
            let result = scanner::run_all_scans(cli, sections).await;
            if cli.json { to_json(&result) } else { display::render(&result, opts) }
        }
        Some(kind) => {
            let (result, logo) = focused_scan(kind, cli).await;
            if cli.json { to_json(&result) } else { display_sub::render_focused(&result, logo, opts) }
        }
    }
}

fn to_json(result: &impl serde::Serialize) -> String {
    let mut json = serde_json::to_string_pretty(result).unwrap_or_default();
    json.push('\n');
    json
}

/// Print without a panic when the reader has gone, as in `opsfetch | head`.
fn print_output(text: &str) {
    let mut stdout = std::io::stdout().lock();
    if stdout.write_all(text.as_bytes()).and_then(|()| stdout.flush()).is_err() {
        std::process::exit(0);
    }
}

fn unknown_tech(raw: &str) -> ! {
    eprintln!("opsfetch: unknown technology '{raw}'");
    eprintln!();
    eprintln!("Supported technologies:");
    eprintln!("  kubernetes  (k8s)");
    eprintln!("  terraform   (tf)");
    eprintln!("  ansible");
    eprintln!("  github-actions (gha)");
    eprintln!("  docker");
    eprintln!("  gitops      (flux, argocd, argo)");
    eprintln!("  git");
    std::process::exit(1);
}

async fn focused_scan(kind: TechKind, cli: &Cli) -> (scanner::FocusedResult, &'static art::Logo) {
    match kind {
        TechKind::Kubernetes    => (scanner::scan_k8s(cli).await,            &art::LOGO_K8S),
        TechKind::Terraform     => (scanner::scan_terraform(cli).await,      &art::LOGO_TERRAFORM),
        TechKind::Ansible       => (scanner::scan_ansible(cli).await,        &art::LOGO_ANSIBLE),
        TechKind::GithubActions => (scanner::scan_github_actions(cli).await, &art::LOGO_GITHUB_ACTIONS),
        TechKind::Docker        => (scanner::scan_docker(cli).await,         &art::LOGO_DOCKER),
        TechKind::GitOps        => (scanner::scan_gitops(cli).await,         &art::LOGO_GITOPS),
        TechKind::Git           => (scanner::scan_git(cli).await,            &art::LOGO_GIT),
    }
}

fn terminal_width() -> usize {
    use terminal_size::{terminal_size, Width};
    terminal_size().map_or(120, |(Width(w), _)| w as usize)
}
