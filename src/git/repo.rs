use super::GitInfo;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn collect(root: &Path) -> GitInfo {
    // The search upwards needs the full path, a relative one ends at the current folder
    let Ok(root) = root.canonicalize() else { return GitInfo::default() };
    let repo = match gix::discover(root) {
        Ok(r) => r,
        Err(_) => return GitInfo::default(),
    };

    let branch               = get_branch(&repo);
    let last_commit_relative = get_last_commit_relative(&repo);
    let repo_size_kb         = get_git_dir_size_kb(repo.common_dir());
    let commit_count         = get_commit_count(&repo);

    GitInfo { branch, last_commit_relative, repo_size_kb, commit_count }
}

pub(crate) fn get_branch(repo: &gix::Repository) -> Option<String> {
    repo.head_name()
        .ok()
        .flatten()
        .map(|r| r.shorten().to_string())
}

fn get_last_commit_relative(repo: &gix::Repository) -> Option<String> {
    let commit = repo.head_commit().ok()?;
    let time   = commit.time().ok()?;
    format_age(time.seconds)
}

/// Seconds since 1970 as the time that has passed since then.
pub(crate) fn format_age(secs: i64) -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
    Some(format_relative(now - secs))
}

fn format_relative(seconds: i64) -> String {
    let s = seconds.max(0) as u64;
    if s < 60                { return format!("{s} seconds ago"); }
    let m = s / 60;
    if m < 60                { return if m == 1 { "1 minute ago".into()  } else { format!("{m} minutes ago") }; }
    let h = m / 60;
    if h < 24                { return if h == 1 { "1 hour ago".into()    } else { format!("{h} hours ago") }; }
    let d = h / 24;
    if d < 30                { return if d == 1 { "1 day ago".into()     } else { format!("{d} days ago") }; }
    let mo = d / 30;
    if mo < 12               { return if mo == 1 { "1 month ago".into()  } else { format!("{mo} months ago") }; }
    let y = mo / 12;
    if y == 1 { "1 year ago".into() } else { format!("{y} years ago") }
}

fn get_commit_count(repo: &gix::Repository) -> Option<u64> {
    let head = repo.head_commit().ok()?;
    let mut count = 0u64;
    let mut ancestors = head.ancestors().all().ok()?;
    while ancestors.next().is_some() {
        count += 1;
    }
    Some(count)
}

pub(crate) fn get_git_dir_size_kb(git_dir: &Path) -> Option<u64> {
    Some(dir_size_recursive(git_dir) / 1024)
}

fn dir_size_recursive(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() { total += dir_size_recursive(&entry.path()); }
        else             { total += meta.len(); }
    }
    total
}
