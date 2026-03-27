use crate::{art, scanner::ScanResult};
use owo_colors::OwoColorize;

// Side-by-side layout needs at least this many columns to look good
const MIN_COLS_FOR_LOGO: u16 = 90;

pub struct RenderOpts {
    pub no_color: bool,
    pub minimal:  bool,
}

pub fn render(result: &ScanResult, opts: &RenderOpts) {
    let use_color = !opts.no_color && std::env::var("NO_COLOR").is_err();
    let minimal   = opts.minimal || crate::terminal_width() < MIN_COLS_FOR_LOGO;
    let info      = build_info_lines(result, use_color);
    render_with_logo(art::LOGO_DEFAULT, &info, minimal, use_color);
}

/// Shared side-by-side (or minimal) renderer used by both the full and focused display paths.
pub(crate) fn render_with_logo(logo: &[&str], info: &[String], minimal: bool, use_color: bool) {
    if minimal {
        for line in info {
            println!("{}", line);
        }
    } else {
        let logo_w = art::logo_width(logo);
        let rows   = logo.len().max(info.len());
        for i in 0..rows {
            let raw_left = logo.get(i).copied().unwrap_or("");
            let left = if use_color { raw_left.to_string() } else { art::strip_ansi(raw_left) };
            let right = info.get(i).map(|s| s.as_str()).unwrap_or("");
            println!("{:<width$}  {}", left, right, width = logo_w);
        }
    }
}

// ── Info line builder ─────────────────────────────────────────────────────────

fn build_info_lines(result: &ScanResult, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();

    // ── Kubernetes Manifests (Blue) ─────────────────────────────────────
    {
        let km = &result.k8s_manifests;
        let total_resources: usize = km.resource_counts.values().sum();
        if total_resources > 0 {
            v.push(hdr("Kubernetes", uc, C::Blue));

            // Resource composition — top kinds
            let mut sorted: Vec<(&String, &usize)> = km.resource_counts.iter().collect();
            sorted.sort_by(|a, b| b.1.cmp(a.1));
            let top: Vec<String> = sorted.iter().take(6)
                .map(|(k, c)| format!("{}: {}", k, c))
                .collect();
            v.push(kv("  Resources", &format!("{} ({})", total_resources, top.join(", ")), uc, C::Blue));

            if !km.namespaces.is_empty() {
                v.push(kv("  Namespaces", &format!("{}", km.namespaces.len()), uc, C::Blue));
            }
            if !km.crds.is_empty() {
                let crd_list: Vec<&str> = km.crds.iter().map(|s| s.as_str()).collect();
                v.push(kv("  CRDs", &crd_list.join(", "), uc, C::Blue));
            }
            if !km.images.is_empty() {
                v.push(kv("  Images", &format!("{} unique", km.images.len()), uc, C::Blue));
            }

            // Resource footprint
            if km.total_cpu_millicores > 0 || km.total_memory_mib > 0 {
                v.push(String::new());
                v.push(hdr("  Resource Requests", uc, C::Blue));
                if km.total_cpu_millicores > 0 {
                    v.push(kv("    CPU", &format!("{}m", km.total_cpu_millicores), uc, C::Blue));
                }
                if km.total_memory_mib > 0 {
                    v.push(kv("    Memory", &format_memory(km.total_memory_mib), uc, C::Blue));
                }
            }
            if km.pvc_count > 0 {
                v.push(kv("    Storage", &format!("{} PVC(s), {}", km.pvc_count, format_memory(km.total_pvc_mib)), uc, C::Blue));
            }

            v.push(String::new());
        }
    }

    // ── GitOps (Purple) ───────────────────────────────────────────────────
    let go = &result.gitops;
    let has_gitops = go.flux.is_some() || go.argocd.is_some() || !go.helm_charts.is_empty();
    if has_gitops {
        v.push(hdr("GitOps", uc, C::Purple));

        if let Some(flux) = &go.flux {
            v.push(kv("  Flux CD", "", uc, C::Purple));
            v.push(kv("    Kustomizations", &flux.kustomizations.to_string(), uc, C::Purple));
            if flux.helm_releases > 0 {
                v.push(kv("    Helm Releases", &flux.helm_releases.to_string(), uc, C::Purple));
            }
            if flux.git_repositories > 0 {
                v.push(kv("    Git Sources", &flux.git_repositories.to_string(), uc, C::Purple));
            }
            if flux.helm_repositories > 0 {
                v.push(kv("    Helm Sources", &flux.helm_repositories.to_string(), uc, C::Purple));
            }
            if flux.oci_repositories > 0 {
                v.push(kv("    OCI Sources", &flux.oci_repositories.to_string(), uc, C::Purple));
            }
        }

        if let Some(argo) = &go.argocd {
            v.push(kv("  ArgoCD", "", uc, C::Purple));
            v.push(kv("    Applications", &argo.applications.to_string(), uc, C::Purple));
            if argo.application_sets > 0 {
                v.push(kv("    ApplicationSets", &argo.application_sets.to_string(), uc, C::Purple));
            }
            if argo.auto_sync_count > 0 {
                let s = format!("{} / {}", argo.auto_sync_count, argo.applications);
                v.push(kv("    Auto-Sync", &s, uc, C::Purple));
            }
        }

        if !go.helm_charts.is_empty() {
            v.push(String::new());
            v.push(kv("  Helm Charts", &format!("({})", go.helm_charts.len()), uc, C::Purple));
            const MAX_CHARTS: usize = 5;
            for chart in go.helm_charts.iter().take(MAX_CHARTS) {
                v.push(kv(&format!("    {}", chart.name), &chart.version, uc, C::Purple));
            }
            if go.helm_charts.len() > MAX_CHARTS {
                let extra = go.helm_charts.len() - MAX_CHARTS;
                v.push(dim_line(&format!("    … {} more", extra), uc));
            }
        }

        v.push(String::new());
    }

    // ── IaC (Purple-ish, same family) ─────────────────────────────────────
    let has_iac = result.iac.terraform.is_some() || result.iac.ansible.is_some();
    if has_iac {
        v.push(hdr("Infrastructure as Code", uc, C::Purple));
        if let Some(tf) = &result.iac.terraform {
            let prov = if tf.providers.is_empty() {
                String::new()
            } else {
                format!(" | {}", tf.providers.join(", "))
            };
            v.push(kv("  Terraform", &format!("{} files{}", tf.tf_file_count, prov), uc, C::Purple));
        }
        if let Some(ans) = &result.iac.ansible {
            v.push(kv(
                "  Ansible",
                &format!(
                    "{} {}, {} {}",
                    ans.role_count,
                    if ans.role_count == 1 { "role" } else { "roles" },
                    ans.playbook_count,
                    if ans.playbook_count == 1 { "playbook" } else { "playbooks" },
                ),
                uc,
                C::Purple,
            ));
        }
        v.push(String::new());
    }

    // ── CI/CD (Cyan) ──────────────────────────────────────────────────────
    if !result.cicd.workflows.is_empty() {
        v.push(hdr("CI/CD", uc, C::Cyan));
        let names: Vec<&str> = result.cicd.workflows.iter().map(|w| w.name.as_str()).collect();
        v.push(kv("  Workflows", &names.join(", "), uc, C::Cyan));
        if result.cicd.workflows.iter().any(|w| w.has_codeql) {
            v.push(kv("  CodeQL", "enabled", uc, C::Cyan));
        }
        if result.cicd.workflows.iter().any(|w| w.has_secret_scanning) {
            v.push(kv("  Secret Scanning", "enabled", uc, C::Cyan));
        }
        v.push(String::new());
    }

    // ── Containers (Green) ────────────────────────────────────────────────
    if !result.container.base_images.is_empty() || result.container.has_compose {
        v.push(hdr("Containers", uc, C::Green));
        if !result.container.base_images.is_empty() {
            let mut seen = std::collections::HashSet::new();
            let uniq: Vec<&str> = result.container.base_images.iter()
                .filter(|i| seen.insert(i.as_str()))
                .map(|s| s.as_str())
                .collect();
            v.push(kv("  Base Images", &uniq.join(", "), uc, C::Green));
        }
        if result.container.has_compose {
            v.push(kv("  Compose", &format!("yes ({} images)", result.container.total_image_count), uc, C::Green));
        }
        v.push(String::new());
    }

    // ── Git ───────────────────────────────────────────────────────────────
    let g = &result.git;
    if g.branch.is_some() || g.last_commit_relative.is_some() {
        v.push(hdr("Git", uc, C::White));
        if let Some(b) = &g.branch {
            v.push(kv("  Branch", b, uc, C::White));
        }
        if let Some(c) = &g.last_commit_relative {
            v.push(kv("  Last Commit", c, uc, C::White));
        }
        if let Some(kb) = g.repo_size_kb {
            v.push(kv("  Size", &format!("{} KB", fmt_num(kb as usize)), uc, C::White));
        }
    }

    // ── LOC bar ───────────────────────────────────────────────────────────
    if result.loc.total_loc > 0 {
        v.push(String::new());
        v.push(hdr("LOC Breakdown", uc, C::White));
        v.push(loc_bar(&result.loc, uc));
        for line in loc_legend(&result.loc, uc) {
            v.push(line);
        }
    }

    // ── Scan duration (always last) ───────────────────────────────────────
    v.push(String::new());
    v.push(dim_line(&format!("  scanned in {}ms", result.scan_ms), uc));

    v
}

// ── Colour helpers ────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub(crate) enum C { Blue, Purple, Cyan, Green, White, Red, Orange }

pub(crate) fn hdr(title: &str, uc: bool, c: C) -> String {
    if !uc { return title.to_string(); }
    match c {
        C::Blue   => format!("{}", title.bright_blue().bold()),
        C::Purple => format!("{}", title.bright_purple().bold()),
        C::Cyan   => format!("{}", title.bright_cyan().bold()),
        C::Green  => format!("{}", title.bright_green().bold()),
        C::White  => format!("{}", title.white().bold()),
        C::Red    => format!("{}", title.red().bold()),
        C::Orange => format!("{}", title.truecolor(240, 80, 50).bold()),
    }
}

pub(crate) fn kv(label: &str, value: &str, uc: bool, c: C) -> String {
    if !uc { return format!("{:<26}{}", label, value); }
    let lbl = match c {
        C::Blue   => format!("{}", label.blue()),
        C::Purple => format!("{}", label.purple()),
        C::Cyan   => format!("{}", label.cyan()),
        C::Green  => format!("{}", label.green()),
        C::White  => format!("{}", label.bright_white()),
        C::Red    => format!("{}", label.red()),
        C::Orange => format!("{}", label.truecolor(240, 80, 50)),
    };
    // Left-pad the value to align columns (label is at most 26 visible chars)
    let pad = 26usize.saturating_sub(label.len());
    format!("{}{:>pad$}{}", lbl, "", value, pad = pad)
}

pub(crate) fn dim_line(s: &str, uc: bool) -> String {
    if uc { format!("{}", s.dimmed()) } else { s.to_string() }
}

// ── LOC bar ───────────────────────────────────────────────────────────────────

const BAR_W: usize = 42;

fn loc_bar(loc: &crate::loc::LocInfo, uc: bool) -> String {
    let total = loc.total_loc;
    let mut exact: Vec<f64> = loc.categories.iter()
        .map(|c| c.loc as f64 / total as f64 * BAR_W as f64)
        .collect();
    let mut floored: Vec<usize> = exact.iter().map(|x| *x as usize).collect();
    let rem = BAR_W - floored.iter().sum::<usize>();
    let mut fracs: Vec<(usize, f64)> = exact.iter_mut().enumerate()
        .map(|(i, x)| (i, *x - floored[i] as f64)).collect();
    fracs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    for (i, _) in fracs.iter().take(rem) { floored[*i] += 1; }

    let mut bar = String::from("  ");
    if uc {
        for (cat, n) in loc.categories.iter().zip(&floored) {
            let (r, g, b) = cat.color;
            for _ in 0..*n { bar.push_str(&format!("{}", "█".truecolor(r, g, b))); }
        }
    } else {
        for (_, n) in loc.categories.iter().zip(&floored) {
            for _ in 0..*n { bar.push('█'); }
        }
    }
    bar.push_str(&format!("  {:>6} lines", fmt_num(total)));
    bar
}

fn loc_legend(loc: &crate::loc::LocInfo, uc: bool) -> Vec<String> {
    let total = loc.total_loc;
    const MAX: usize = 58;
    let mut lines = Vec::new();
    let mut cur = String::from("  ");
    let mut vis = 2usize;

    for cat in &loc.categories {
        let pct  = cat.loc as f64 / total as f64 * 100.0;
        let plain = format!("■ {} {:.1}%  ", cat.name, pct);
        if vis + plain.len() > MAX && vis > 2 {
            lines.push(cur.trim_end().to_string());
            cur = String::from("  ");
            vis = 2;
        }
        if uc {
            let (r, g, b) = cat.color;
            cur.push_str(&format!("{}  ", "■".truecolor(r, g, b)));
            cur.push_str(&format!("{} {:.1}%  ", cat.name, pct));
        } else {
            cur.push_str(&plain);
        }
        vis += plain.len();
    }
    if vis > 2 { lines.push(cur.trim_end().to_string()); }
    lines
}

fn format_memory(mib: u64) -> String {
    if mib >= 1024 {
        let gib = mib as f64 / 1024.0;
        if gib == gib.floor() {
            format!("{} GiB", gib as u64)
        } else {
            format!("{:.1} GiB", gib)
        }
    } else {
        format!("{} MiB", mib)
    }
}

fn fmt_num(n: usize) -> String {
    let s = n.to_string();
    let mut r = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { r.push(','); }
        r.push(ch);
    }
    r.chars().rev().collect()
}
