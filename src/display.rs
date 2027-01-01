use crate::{art::{self, Logo}, frame::{frame_lines, EDGES}, scanner::ScanResult};
use owo_colors::OwoColorize;

// Side-by-side layout needs at least this many columns to look good
const MIN_COLS_FOR_LOGO: usize = 90;

/// Space between the logo and the text
const GAP: usize = 3;

/// Column where the values start
const LABEL_W: usize = 22;

#[derive(Clone, Copy)]
pub struct RenderOpts {
    pub color:   bool,
    pub minimal: bool,
    /// Terminal width in columns
    pub width:   usize,
}

impl RenderOpts {
    pub(crate) fn shows_logo(&self) -> bool {
        !self.minimal && self.width >= MIN_COLS_FOR_LOGO
    }

    /// Columns left next to the logo, or all of them without one.
    pub(crate) fn text_width(&self, logo: &Logo) -> usize {
        if self.shows_logo() { self.width - logo.width() - GAP } else { self.width }
    }

    /// Columns left for a value next to its label.
    fn value_width(&self, logo: &Logo) -> usize {
        // The frame takes some columns, but the indent in front of the label goes
        let frame = if self.shows_logo() { EDGES - 2 } else { 0 };
        self.text_width(logo).saturating_sub(frame + LABEL_W)
    }
}

pub fn render(result: &ScanResult, opts: &RenderOpts) -> String {
    let logo = &art::LOGO_DEFAULT;
    let info = build_info_lines(result, opts.color, opts.value_width(logo));
    render_with_logo(logo, &frame_lines(info, logo, opts), opts)
}

/// Shared side-by-side (or minimal) renderer used by both the full and focused display paths.
pub(crate) fn render_with_logo(logo: &Logo, info: &[String], opts: &RenderOpts) -> String {
    let mut out = String::new();
    if opts.shows_logo() {
        let art   = logo.render(opts.color);
        let blank = " ".repeat(logo.width());
        let room  = opts.width - logo.width() - GAP;
        out.push('\n');
        for i in 0..art.len().max(info.len()) {
            let left  = art.get(i).unwrap_or(&blank);
            let right = info.get(i).map(|line| fit(line, room)).unwrap_or_default();
            let line  = format!("{left}{:GAP$}{right}", "");
            out.push_str(line.trim_end());
            out.push('\n');
        }
        out.push('\n');
    } else {
        for line in info {
            out.push_str(fit(line, opts.width).trim_end());
            out.push('\n');
        }
    }
    if opts.color && !has_truecolor() { to_256_colors(&out) } else { out }
}

/// Cut a line to `width` visible columns. Colour codes take no space.
pub(crate) fn fit(line: &str, width: usize) -> String {
    let mut out     = String::with_capacity(line.len());
    let mut visible = 0;
    let mut chars   = line.chars();
    let total       = visible_len(line);
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            out.push(ch);
            for c in chars.by_ref() {
                out.push(c);
                if c == 'm' { break; }
            }
            continue;
        }
        if total > width && visible + 1 >= width {
            out.push('…');
            if line.contains('\x1b') { out.push_str("\x1b[0m"); }
            break;
        }
        out.push(ch);
        visible += 1;
    }
    out
}

pub(crate) fn visible_len(s: &str) -> usize {
    let mut in_code = false;
    s.chars()
        .filter(|&ch| match (in_code, ch) {
            (true, 'm')    => { in_code = false; false }
            (true, _)      => false,
            (_, '\x1b')    => { in_code = true; false }
            _              => true,
        })
        .count()
}

/// Join as many items as fit and say how many are left: `a, b, +3 more`.
fn join_fit<S: AsRef<str>>(items: &[S], width: usize) -> String {
    let all = items.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(", ");
    if all.chars().count() <= width {
        return all;
    }
    let mut out = String::new();
    for (i, item) in items.iter().enumerate() {
        let sep  = if i == 0 { "" } else { ", " };
        let left = items.len() - i - 1;
        // Keep room for the note unless this is the last item
        let note = if left > 0 { format!(", +{left} more").len() } else { 0 };
        if i > 0 && out.chars().count() + sep.len() + item.as_ref().chars().count() + note > width {
            return format!("{out}, +{} more", items.len() - i);
        }
        out.push_str(sep);
        out.push_str(item.as_ref());
    }
    out
}

// ── Terminals without 24-bit colour ───────────────────────────────────────────

fn has_truecolor() -> bool {
    std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit")
        || std::env::var("TERM").is_ok_and(|t| t.contains("direct") || t.contains("kitty") || t.contains("ghostty") || t.contains("alacritty"))
}

/// Replace 24-bit colour codes (`38;2;r;g;b`) with the nearest of the 256 standard colours.
fn to_256_colors(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, part) in text.split("\x1b[").enumerate() {
        if i == 0 {
            out.push_str(part);
            continue;
        }
        out.push_str("\x1b[");
        let Some((code, rest)) = part.split_once('m') else {
            out.push_str(part);
            continue;
        };
        let nums: Vec<u8> = code.split(';').filter_map(|n| n.parse().ok()).collect();
        match nums[..] {
            [layer @ (38 | 48), 2, r, g, b] => out.push_str(&format!("{layer};5;{}", nearest_256(r, g, b))),
            _ => out.push_str(code),
        }
        out.push('m');
        out.push_str(rest);
    }
    out
}

fn nearest_256(r: u8, g: u8, b: u8) -> u8 {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let level = |v: u8| (0..6u8).min_by_key(|&i| LEVELS[i as usize].abs_diff(v)).unwrap_or(0);
    let dist  = |c: [u8; 3]| -> u32 {
        [r, g, b].iter().zip(c).map(|(a, b)| u32::from(a.abs_diff(b)).pow(2)).sum()
    };
    let (ri, gi, bi) = (level(r), level(g), level(b));
    let cube = [LEVELS[ri as usize], LEVELS[gi as usize], LEVELS[bi as usize]];
    // The grey ramp is finer than the cube
    let avg  = (u32::from(r) + u32::from(g) + u32::from(b)) / 3;
    let step = (avg.saturating_sub(3) / 10).min(23) as u8;
    let grey = 8 + step * 10;
    if dist([grey; 3]) < dist(cube) { 232 + step } else { 16 + 36 * ri + 6 * gi + bi }
}

// ── Info line builder ─────────────────────────────────────────────────────────

fn build_info_lines(result: &ScanResult, uc: bool, value_w: usize) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();

    // ── Live cluster (Blue), only with --live ───────────────────────────
    if let Some(k8s) = &result.k8s {
        v.push(hdr("Cluster", uc, C::Blue));
        if let Some(context) = &k8s.context {
            v.push(kv("  Context", context, uc, C::Blue));
        }
        let ready = k8s.node_statuses.iter().filter(|n| n.ready).count();
        v.push(kv("  Nodes", &format!("{} / {} ready", ready, k8s.node_statuses.len()), uc, C::Blue));
        for (label, pods) in [("  Crash Loops", &k8s.crashloop_pods), ("  Pending Pods", &k8s.pending_pods)] {
            if !pods.is_empty() {
                v.push(kv(label, &format!("{} ({})", pods.len(), join_fit(pods, value_w.saturating_sub(6))), uc, C::Red));
            }
        }
        v.push(String::new());
    }

    // ── Kubernetes Manifests (Blue) ─────────────────────────────────────
    {
        let km = &result.k8s_manifests;
        let total_resources: usize = km.resource_counts.values().sum();
        if total_resources > 0 {
            v.push(hdr("Kubernetes", uc, C::Blue));

            // Resource composition — top kinds
            let mut sorted: Vec<(&String, &usize)> = km.resource_counts.iter().collect();
            sorted.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
            let kinds: Vec<String> = sorted.iter().map(|(k, c)| format!("{c} {k}")).collect();
            v.push(kv("  Resources", &total_resources.to_string(), uc, C::Blue));
            v.extend(kv_list("  Kinds", &kinds, value_w, uc, C::Blue));

            if !km.namespaces.is_empty() {
                v.push(kv("  Namespaces", &format!("{}", km.namespaces.len()), uc, C::Blue));
            }
            if !km.crds.is_empty() {
                let crd_list: Vec<&str> = km.crds.iter().map(|s| s.as_str()).collect();
                v.extend(kv_list("  Custom Kinds", &crd_list, value_w, uc, C::Blue));
            }
            if !km.images.is_empty() {
                v.push(kv("  Images", &format!("{} unique", km.images.len()), uc, C::Blue));
            }

            // Resource footprint
            if km.total_cpu_millicores > 0 || km.total_memory_mib > 0 {
                v.push(kv("  Requests", &format!(
                    "{} CPU, {} memory", format_cores(km.total_cpu_millicores), format_memory(km.total_memory_mib),
                ), uc, C::Blue));
            }
            if km.pvc_count > 0 {
                v.push(kv("  Storage", &format!(
                    "{} in {} {}", format_memory(km.total_pvc_mib), km.pvc_count, plural(km.pvc_count, "PVC"),
                ), uc, C::Blue));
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
            v.push(kv("  Helm Charts", &go.helm_charts.len().to_string(), uc, C::Purple));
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
            v.push(kv("  Terraform", &format!(
                "{} {}, {} {}",
                tf.tf_file_count, plural(tf.tf_file_count, "file"),
                tf.module_count,  plural(tf.module_count, "module"),
            ), uc, C::Purple));
            if !tf.providers.is_empty() {
                v.extend(kv_list("  Providers", &tf.providers, value_w, uc, C::Purple));
            }
        }
        if let Some(ans) = &result.iac.ansible {
            v.push(kv(
                "  Ansible",
                &format!(
                    "{} {}, {} {}",
                    ans.role_count,
                    plural(ans.role_count, "role"),
                    ans.playbook_count,
                    plural(ans.playbook_count, "playbook"),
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
        v.extend(kv_list("  Workflows", &names, value_w, uc, C::Cyan));
        if result.cicd.workflows.iter().any(|w| w.has_codeql) {
            v.push(kv("  CodeQL", "enabled", uc, C::Cyan));
        }
        if result.cicd.workflows.iter().any(|w| w.has_secret_scanning) {
            v.push(kv("  Secret Scanning", "enabled", uc, C::Cyan));
        }
        v.push(String::new());
    }

    // ── Containers (Green) ────────────────────────────────────────────────
    if result.container.dockerfile_count > 0 || result.container.has_compose {
        v.push(hdr("Containers", uc, C::Green));
        if result.container.dockerfile_count > 0 {
            v.push(kv("  Dockerfiles", &result.container.dockerfile_count.to_string(), uc, C::Green));
        }
        if !result.container.base_images.is_empty() {
            let mut seen = std::collections::HashSet::new();
            let uniq: Vec<&str> = result.container.base_images.iter()
                .filter(|i| seen.insert(i.as_str()))
                .map(|s| s.as_str())
                .collect();
            v.extend(kv_list("  Base Images", &uniq, value_w, uc, C::Green));
        }
        if result.container.has_compose {
            v.push(kv("  Compose", &format!(
                "{} {}", result.container.compose_image_count, plural(result.container.compose_image_count, "image"),
            ), uc, C::Green));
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
        if let Some(n) = g.commit_count {
            v.push(kv("  Commits", &fmt_num(n as usize), uc, C::White));
        }
        if let Some(kb) = g.repo_size_kb {
            v.push(kv("  Size", &format_kib(kb), uc, C::White));
        }
    }

    // ── LOC bar ───────────────────────────────────────────────────────────
    if result.loc.total_loc > 0 {
        v.push(String::new());
        v.push(format!(
            "{}{}",
            hdr("Lines of Code", uc, C::White),
            dim_line(&format!(" · {}", fmt_num(result.loc.total_loc)), uc),
        ));
        v.push(loc_bar(&result.loc, uc));
        for line in loc_legend(&result.loc, uc) {
            v.push(line);
        }
    }

    if v.is_empty() {
        v.push(dim_line("No ops tooling found here", uc));
    }

    // ── Scan duration (always last) ───────────────────────────────────────
    v.push(String::new());
    v.push(dim_line(&format!("  scanned in {}ms", result.scan_ms), uc));

    v
}

// ── Colour helpers ────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
pub(crate) enum C {
    Blue, Purple, Cyan, Green, White, Red, Orange,
    /// The main colour of a logo
    Logo(u8, u8, u8),
}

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
        C::Logo(r, g, b) => format!("{}", title.truecolor(r, g, b).bold()),
    }
}

pub(crate) fn kv(label: &str, value: &str, uc: bool, c: C) -> String {
    // At least one space, also after a very long label
    let pad = LABEL_W.saturating_sub(label.chars().count()).max(1);
    if !uc { return format!("{label}{:pad$}{value}", ""); }
    let lbl = match c {
        C::Blue   => format!("{}", label.blue()),
        C::Purple => format!("{}", label.purple()),
        C::Cyan   => format!("{}", label.cyan()),
        C::Green  => format!("{}", label.green()),
        C::White  => format!("{}", label.bright_white()),
        C::Red    => format!("{}", label.red()),
        C::Orange => format!("{}", label.truecolor(240, 80, 50)),
        C::Logo(r, g, b) => format!("{}", label.truecolor(r, g, b)),
    };
    format!("{lbl}{:pad$}{value}", "")
}

/// A list next to its label, on two lines if it is long.
fn kv_list<S: AsRef<str>>(label: &str, items: &[S], width: usize, uc: bool, c: C) -> Vec<String> {
    let mut first = 0;
    let mut used  = 0;
    for item in items {
        // Every item but the last is followed by a comma
        let len = item.as_ref().chars().count() + usize::from(first + 1 < items.len());
        if first > 0 && used + 1 + len > width { break; }
        used += len + usize::from(first > 0);
        first += 1;
    }
    if first == items.len() {
        return vec![kv(label, &join_fit(items, width), uc, c)];
    }
    let head: Vec<&str> = items[..first].iter().map(AsRef::as_ref).collect();
    vec![
        kv(label, &format!("{},", head.join(", ")), uc, c),
        kv("", &join_fit(&items[first..], width), uc, c),
    ]
}

pub(crate) fn dim_line(s: &str, uc: bool) -> String {
    if uc { format!("{}", s.dimmed()) } else { s.to_string() }
}

// ── LOC bar ───────────────────────────────────────────────────────────────────

const BAR_W: usize = 42;

pub(crate) fn loc_bar(loc: &crate::loc::LocInfo, uc: bool) -> String {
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
    bar
}

pub(crate) fn loc_legend(loc: &crate::loc::LocInfo, uc: bool) -> Vec<String> {
    let total = loc.total_loc;
    const MAX: usize = BAR_W + 4;
    let mut lines = Vec::new();
    let mut cur = String::from("  ");
    let mut vis = 2usize;

    for cat in &loc.categories {
        let pct  = cat.loc as f64 / total as f64 * 100.0;
        let plain = format!("■ {} {:.1}%  ", cat.name, pct);
        if vis + plain.chars().count() > MAX && vis > 2 {
            lines.push(cur.trim_end().to_string());
            cur = String::from("  ");
            vis = 2;
        }
        if uc {
            let (r, g, b) = cat.color;
            cur.push_str(&format!("{} ", "■".truecolor(r, g, b)));
            cur.push_str(&format!("{} {:.1}%  ", cat.name, pct));
        } else {
            cur.push_str(&plain);
        }
        vis += plain.chars().count();
    }
    if vis > 2 { lines.push(cur.trim_end().to_string()); }
    lines
}

/// `4500` milli-cores → `4.5`
pub(crate) fn format_cores(millis: u64) -> String {
    let cores = format!("{:.2}", millis as f64 / 1000.0);
    cores.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub(crate) fn plural(n: usize, word: &str) -> String {
    if n == 1 { word.to_string() } else { format!("{word}s") }
}

pub(crate) fn format_kib(kib: u64) -> String {
    if kib >= 1024 { format_memory(kib / 1024) } else { format!("{kib} KiB") }
}

pub(crate) fn format_memory(mib: u64) -> String {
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

pub(crate) fn fmt_num(n: usize) -> String {
    let s = n.to_string();
    let mut r = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { r.push(','); }
        r.push(ch);
    }
    r.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_are_cut_without_counting_colour() {
        assert_eq!(fit("abcdef", 6), "abcdef");
        assert_eq!(fit("abcdefg", 6), "abcde…");
        assert_eq!(fit("\x1b[34mabcdef\x1b[39m", 6), "\x1b[34mabcdef\x1b[39m");
        assert_eq!(visible_len(&fit("\x1b[34mabcdefg\x1b[39m", 6)), 6);
    }

    #[test]
    fn lists_say_what_was_left_out() {
        assert_eq!(join_fit(&["one", "two", "three"], 15), "one, two, three");
        assert_eq!(join_fit(&["one", "two", "three"], 14), "one, +2 more");
        assert_eq!(join_fit(&["much-too-long"], 3), "much-too-long");
    }

    #[test]
    fn long_lists_use_a_second_line() {
        let items = ["one", "two", "three", "four", "five"];
        let lines = kv_list("L", &items, 13, false, C::Blue);
        let values: Vec<&str> = lines.iter().map(|l| l[LABEL_W..].trim_end()).collect();
        assert_eq!(values, ["one, two,", "three, +2 more"]);
        assert_eq!(kv_list("L", &items[..3], 15, false, C::Blue).len(), 1);
    }

    #[test]
    fn colours_fall_back_to_the_256_palette() {
        assert_eq!(to_256_colors("\x1b[38;2;255;0;0mx\x1b[0m"), "\x1b[38;5;196mx\x1b[0m");
        assert_eq!(nearest_256(128, 128, 128), 244);
        assert_eq!(to_256_colors("plain\x1b[1mbold"), "plain\x1b[1mbold");
    }

    #[test]
    fn numbers() {
        assert_eq!(format_cores(4500), "4.5");
        assert_eq!(format_cores(2000), "2");
        assert_eq!(format_memory(1536), "1.5 GiB");
        assert_eq!(fmt_num(1234567), "1,234,567");
    }
}
