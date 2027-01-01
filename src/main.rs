mod art;
mod art_data;
mod config;
mod config_file;
mod display;
mod display_os;
mod display_pc;
mod display_repo;
mod display_gitops;
mod display_sub;
mod frame;
mod scanner;

mod k8s;
mod iac;
mod cicd;
mod container;
mod git;
mod gitops;
mod loc;
mod manifest;
mod os;
mod repo;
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
    Os,
    Pc,
    Repo,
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
        "os" | "system"                       => Some(TechKind::Os),
        "pc" | "hardware" | "hw"              => Some(TechKind::Pc),
        "repo" | "repository"                 => Some(TechKind::Repo),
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
        None if is_plain_home(cli) => {
            let (result, logo) = focused_scan(TechKind::Os, cli).await;
            display_sub::render_focused(&result, logo, opts)
        }
        None => {
            let result = scanner::run_all_scans(cli, sections).await;
            if cli.json {
                return to_json(&result);
            }
            // Without an ops stack another view says more
            let other = if result.has_ops() { None } else { other_view(&result, cli) };
            match other {
                Some(kind) => {
                    let (result, logo) = focused_scan(kind, cli).await;
                    display_sub::render_focused(&result, logo, opts)
                }
                None => display::render(&result, opts),
            }
        }
        Some(kind) => {
            let (result, logo) = focused_scan(kind, cli).await;
            if cli.json { to_json(&result) } else { display_sub::render_focused(&result, logo, opts) }
        }
    }
}

/// Whether opsfetch was simply started in the home folder. Reading all of it would
/// take long and find the ops stacks of every project in there.
fn is_plain_home(cli: &Cli) -> bool {
    !cli.json
        && !cli.live
        && cli.path.as_os_str() == "."
        && std::env::var_os("HOME").is_some_and(|home| std::env::current_dir().is_ok_and(|dir| dir == *home))
        && !std::path::Path::new(".git").exists()
}

/// The view for a place without an ops stack: the repository if it is one, or else
/// this machine, but only if no folder was asked for.
fn other_view(result: &scanner::ScanResult, cli: &Cli) -> Option<TechKind> {
    if result.git.repo_size_kb.is_some() {
        Some(TechKind::Repo)
    } else if cli.path.as_os_str() == "." {
        Some(TechKind::Os)
    } else {
        None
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
    eprintln!("opsfetch: unknown view '{raw}'");
    eprintln!();
    eprintln!("Views:");
    eprintln!("  os          (system)");
    eprintln!("  pc          (hardware, hw)");
    eprintln!("  repo        (repository)");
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
        TechKind::Pc            => (scanner::scan_pc().await,                &art::LOGO_PC),
        TechKind::Os => {
            let result = scanner::scan_os().await;
            let logo   = display_os::logo(&result);
            (result, logo)
        }
        TechKind::Repo => {
            let result = scanner::scan_repo(cli).await;
            let logo   = display_repo::logo(&result);
            (result, logo)
        }
    }
}

fn terminal_width() -> usize {
    use terminal_size::{terminal_size, Width};
    terminal_size().map_or(120, |(Width(w), _)| w as usize)
}
