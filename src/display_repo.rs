use crate::{
    art::{self, Logo},
    display::{dim_line, fmt_num, format_kib, hdr, loc_bar, loc_legend, RenderOpts},
    frame::{add_blocks, lines, paint, Block},
    loc::{LocCategory, LocInfo},
    repo::{Changes, RepoInfo, Upstream},
    scanner::FocusedResult,
};

const MAX_AUTHORS:   usize = 3;
const MAX_LANGUAGES: usize = 6;

/// The logo of the main language, or of git if there is none for it.
pub fn logo(result: &FocusedResult) -> &'static Logo {
    let FocusedResult::Repo(Some(info)) = result else { return &art::LOGO_GIT };
    match info.languages.categories.first().map(|c| c.name) {
        Some("Rust")       => &art::LOGO_RUST,
        Some("Python")     => &art::LOGO_PYTHON,
        Some("Go")         => &art::LOGO_GO,
        Some("JavaScript") => &art::LOGO_JAVASCRIPT,
        Some("TypeScript") => &art::LOGO_TYPESCRIPT,
        Some("C" | "C++")  => &art::LOGO_C,
        Some("HCL")        => &art::LOGO_TERRAFORM,
        Some("Dockerfile") => &art::LOGO_DOCKER,
        _                  => &art::LOGO_GIT,
    }
}

pub(crate) fn build_repo_info(info: Option<&RepoInfo>, logo: &Logo, opts: &RenderOpts) -> Vec<String> {
    let uc = opts.color;
    let c  = logo.main_color();
    let Some(info) = info else {
        return vec![
            hdr("Repository", uc, c),
            dim_line("  Not a git repository", uc),
            dim_line("  Tip: opsfetch os shows this machine", uc),
        ];
    };
    let title = |text: &str| hdr(text, uc, c);
    let mut v = vec![title(&info.name)];
    v.extend(info.description.as_ref().map(|text| dim_line(text, uc)));
    let mut blocks: Vec<Block> = Vec::new();

    // ── Project ───────────────────────────────────────────────────────────
    let head = match (&info.branch, &info.head) {
        (Some(branch), Some(head)) => Some(format!("{branch} ({head})")),
        (None, Some(head))         => Some(format!("{head} (detached)")),
        (Some(branch), None)       => Some(format!("{branch} (no commits)")),
        (None, None)               => None,
    };
    let dependencies: Vec<String> = info.dependencies.iter().map(|d| format!("{} ({})", d.count, d.manager)).collect();
    let list = |items: &[String]| (!items.is_empty()).then(|| items.join(", "));
    blocks.push((title("Project"), lines(vec![
        ("Head",    head),
        ("Changes", info.changes.as_ref().map(format_changes)),
        ("Sync",    info.upstream.as_ref().map(format_upstream)),
        ("Remote",  info.remote.clone()),
        ("Version", info.version.clone()),
        ("License", list(&info.licenses)),
        ("Deps",    list(&dependencies)),
        ("Files",   (info.file_count > 0).then(|| format!("{} · {}", fmt_num(info.file_count), format_kib(info.size_kb)))),
    ], logo, opts)));

    // ── History ───────────────────────────────────────────────────────────
    let history = &info.history;
    if history.commit_count > 0 {
        let count   = |n: usize, one: &str, many: &str| format!("{} {}", fmt_num(n), if n == 1 { one } else { many });
        let shallow = if history.is_shallow { " (shallow clone)" } else { "" };
        let mut rows = vec![
            ("Commits",  Some(format!("{}{shallow}", fmt_num(history.commit_count as usize)))),
            ("Activity", sparkline(&history.activity).map(|line| {
                format!("{} {}", paint(&line, logo.main_rgb(), uc), dim_line("12 months", uc))
            })),
            ("Created",  history.first_commit_relative.clone()),
            ("Updated",  history.last_commit_relative.clone()),
            ("Refs",     Some(format!("{} · {}", count(info.branch_count, "branch", "branches"), count(info.tag_count, "tag", "tags")))),
            ("Git Size", info.git_size_kb.map(format_kib)),
        ];
        for (i, author) in history.authors.iter().take(MAX_AUTHORS).enumerate() {
            let label = if i == 0 { "Authors" } else { "" };
            rows.push((label, Some(format!("{:>3}% {}", percent(author.commits, history.commit_count), author.name))));
        }
        if history.authors.len() > MAX_AUTHORS {
            rows.push(("", Some(dim_line(&format!("… and {} more", fmt_num(history.authors.len() - MAX_AUTHORS)), uc))));
        }
        blocks.push((title("History"), lines(rows, logo, opts)));
    }

    // ── Languages ─────────────────────────────────────────────────────────
    if info.languages.total_loc > 0 {
        let languages = top_languages(&info.languages);
        let total = dim_line(&format!(" · {} lines", fmt_num(languages.total_loc)), uc);
        let bar   = [loc_bar(&languages, uc)].into_iter().chain(loc_legend(&languages, uc));
        // The frame has its own space at the edge
        blocks.push((format!("{}{total}", title("Languages")), bar.map(|line| line.trim_start().to_string()).collect()));
    }
    add_blocks(&mut v, blocks, logo, opts);
    v
}

/// One bar per month, or nothing if nothing happened.
fn sparkline(months: &[u32]) -> Option<String> {
    const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let max = months.iter().copied().max().filter(|max| *max > 0)?;
    // Every month with a commit is higher than one without
    Some(months.iter().map(|n| BARS[(u64::from(*n) * 7).div_ceil(u64::from(max)) as usize]).collect())
}

fn format_upstream(upstream: &Upstream) -> String {
    let parts: Vec<String> = [(upstream.ahead, "to push"), (upstream.behind, "to pull")].iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, what)| format!("{count} {what}"))
        .collect();
    if parts.is_empty() { format!("same as {}", upstream.name) } else { format!("{} ({})", parts.join(", "), upstream.name) }
}

fn percent(part: u64, total: u64) -> u64 {
    (part * 100 + total / 2).checked_div(total).unwrap_or(0)
}

fn format_changes(changes: &Changes) -> String {
    let parts: Vec<String> = [(changes.staged, "staged"), (changes.modified, "modified"), (changes.untracked, "untracked")]
        .iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, what)| format!("{count} {what}"))
        .collect();
    if parts.is_empty() { "none".to_string() } else { parts.join(", ") }
}

/// The largest languages, and the sum of the rest as one.
fn top_languages(all: &LocInfo) -> LocInfo {
    let mut top = all.clone();
    if top.categories.len() > MAX_LANGUAGES + 1 {
        let rest = top.categories.split_off(MAX_LANGUAGES);
        top.categories.push(LocCategory {
            name:  "Other",
            loc:   rest.iter().map(|c| c.loc).sum(),
            color: (90, 90, 90),
        });
    }
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_languages_are_added_up() {
        let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
        let categories: Vec<LocCategory> = names.iter().map(|name| LocCategory { name, loc: 10, color: (0, 0, 0) }).collect();
        let top = top_languages(&LocInfo { categories, total_loc: 80 });
        assert_eq!(top.categories.len(), 7);
        assert_eq!((top.categories[6].name, top.categories[6].loc), ("Other", 20));
    }

    #[test]
    fn activity() {
        assert_eq!(sparkline(&[0, 1, 50, 100]).as_deref(), Some("▁▂▅█"));
        assert_eq!(sparkline(&[0, 0]), None);
    }

    #[test]
    fn distance_to_the_server() {
        let text = |ahead, behind| format_upstream(&Upstream { name: "origin/main".into(), ahead, behind });
        assert_eq!(text(0, 0), "same as origin/main");
        assert_eq!(text(2, 1), "2 to push, 1 to pull (origin/main)");
    }

    #[test]
    fn numbers() {
        assert_eq!(percent(2, 3), 67);
        assert_eq!(percent(0, 0), 0);
        assert_eq!(format_changes(&Changes::default()), "none");
        assert_eq!(format_changes(&Changes { staged: 1, modified: 0, untracked: 2 }), "1 staged, 2 untracked");
    }
}
