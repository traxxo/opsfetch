mod art;
mod config;
mod config_file;
mod display;
mod display_sub;
mod error;
mod scanner;

mod k8s;
mod iac;
mod cicd;
mod container;
mod git;
mod gitops;
mod loc;

use clap::Parser;
use config::Cli;
use display::RenderOpts;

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
    let cli       = Cli::parse();
    let file_cfg  = config_file::load();

    // Build effective render options: CLI flags win, then config file, then defaults
    let opts = RenderOpts {
        no_color: cli.no_color || file_cfg.display.no_color,
        minimal:  cli.minimal  || file_cfg.display.minimal,
    };

    match &cli.tech {
        None => {
            // Full scan -- existing behavior unchanged
            if cli.watch {
                watch_loop(&cli, &opts).await;
            } else {
                let result = scanner::run_all_scans(&cli).await;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&result).unwrap_or_default());
                } else {
                    display::render(&result, &opts);
                }
            }
        }
        Some(raw) => {
            match resolve_tech(raw) {
                None => {
                    // Unknown tech -> stderr, exit 1
                    eprintln!("opsfetch: unknown technology '{}'", raw);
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
                Some(kind) => {
                    if cli.watch {
                        watch_loop_focused(kind, &cli, &opts).await;
                    } else {
                        let (result, logo) = focused_scan(kind, &cli).await;
                        if cli.json {
                            println!("{}", serde_json::to_string_pretty(&result).unwrap_or_default());
                        } else {
                            display_sub::render_focused(&result, logo, &opts);
                        }
                    }
                }
            }
        }
    }
}

async fn focused_scan(kind: TechKind, cli: &Cli) -> (scanner::FocusedResult, &'static [&'static str]) {
    match kind {
        TechKind::Kubernetes    => (scanner::scan_k8s(cli).await,            art::LOGO_K8S),
        TechKind::Terraform     => (scanner::scan_terraform(cli).await,      art::LOGO_TERRAFORM),
        TechKind::Ansible       => (scanner::scan_ansible(cli).await,        art::LOGO_ANSIBLE),
        TechKind::GithubActions => (scanner::scan_github_actions(cli).await, art::LOGO_GITHUB_ACTIONS),
        TechKind::Docker        => (scanner::scan_docker(cli).await,         art::LOGO_DOCKER),
        TechKind::GitOps        => (scanner::scan_gitops(cli).await,         art::LOGO_GITOPS),
        TechKind::Git           => (scanner::scan_git(cli).await,            art::LOGO_GIT),
    }
}

async fn watch_loop(cli: &Cli, opts: &RenderOpts) {
    loop {
        print!("\x1b[2J\x1b[H");
        let _ = std::io::Write::flush(&mut std::io::stdout());

        let result = scanner::run_all_scans(cli).await;
        display::render(&result, opts);

        tokio::time::sleep(std::time::Duration::from_secs(cli.interval)).await;
    }
}

async fn watch_loop_focused(kind: TechKind, cli: &Cli, opts: &RenderOpts) {
    loop {
        print!("\x1b[2J\x1b[H");
        let _ = std::io::Write::flush(&mut std::io::stdout());

        let (result, logo) = focused_scan(kind, cli).await;
        display_sub::render_focused(&result, logo, opts);

        tokio::time::sleep(std::time::Duration::from_secs(cli.interval)).await;
    }
}

pub(crate) fn terminal_width() -> u16 {
    use terminal_size::{terminal_size, Width};
    terminal_size().map(|(Width(w), _)| w).unwrap_or(120)
}
