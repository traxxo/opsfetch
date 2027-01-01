//! The repository as a software project: languages, people, license and history.

mod facts;
mod history;
mod languages;

use crate::{git::repo::{get_branch, get_git_dir_size_kb}, loc::LocInfo};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct RepoInfo {
    pub name:         String,
    pub description:  Option<String>,
    pub branch:       Option<String>,
    /// Short id of the current commit
    pub head:         Option<String>,
    /// Without user name and password
    pub remote:       Option<String>,
    /// The newest tag
    pub version:      Option<String>,
    pub licenses:     Vec<String>,
    pub changes:      Option<Changes>,
    pub upstream:     Option<Upstream>,
    pub branch_count: usize,
    pub tag_count:    usize,
    pub history:      History,
    pub dependencies: Vec<DependencyCount>,
    pub languages:    LocInfo,
    pub file_count:   usize,
    pub size_kb:      u64,
    pub git_size_kb:  Option<u64>,
}

/// Number of files that differ from the last commit.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Changes {
    pub staged:    usize,
    pub modified:  usize,
    pub untracked: usize,
}

/// The branch on the server that the current one follows, as of the last fetch.
#[derive(Debug, PartialEq, Serialize)]
pub struct Upstream {
    pub name:   String,
    pub ahead:  usize,
    pub behind: usize,
}

#[derive(Debug, Default, Serialize)]
pub struct History {
    pub commit_count:          u64,
    /// The clone holds only the newest commits
    pub is_shallow:            bool,
    pub first_commit_relative: Option<String>,
    pub last_commit_relative:  Option<String>,
    /// Commits in each of the last twelve months, the current one last
    pub activity:              [u32; 12],
    /// Most commits first
    pub authors:               Vec<Author>,
}

#[derive(Debug, Serialize)]
pub struct Author {
    pub name:    String,
    pub commits: u64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct DependencyCount {
    pub manager: &'static str,
    pub count:   usize,
}

/// Inspect the whole repository that `path` lies in. None if there is none.
pub fn collect(path: &Path) -> Option<RepoInfo> {
    // The search upwards needs the full path, a relative one ends at the current folder
    let repo = gix::discover(path.canonicalize().ok()?).ok()?;
    // A bare repository has no files to look at
    let root = repo.workdir().map(Path::to_path_buf);

    // The two slow parts do not depend on each other
    let (history, files) = std::thread::scope(|scope| {
        let files   = scope.spawn(|| root.as_deref().map(languages::collect).unwrap_or_default());
        let history = history::collect(&repo);
        (history, files.join().unwrap_or_default())
    });

    let remote = history::remote_url(&repo);
    let folder = root.as_deref().unwrap_or(repo.git_dir());
    Some(RepoInfo {
        name:         project_name(remote.as_deref(), folder),
        branch:       get_branch(&repo),
        head:         repo.head_id().ok().map(|id| id.shorten_or_id().to_string()),
        version:      history::newest_tag(&repo),
        description:  root.as_deref().and_then(facts::description),
        upstream:     history::upstream(&repo),
        licenses:     root.as_deref().map(facts::licenses).unwrap_or_default(),
        changes:      root.as_ref().and_then(|_| history::changes(&repo)),
        branch_count: history::count_branches(&repo),
        tag_count:    history::count_tags(&repo),
        dependencies: root.as_deref().map(facts::dependencies).unwrap_or_default(),
        languages:    files.languages,
        file_count:   files.count,
        size_kb:      files.bytes / 1024,
        git_size_kb:  get_git_dir_size_kb(repo.common_dir()),
        remote,
        history,
    })
}

/// Last part of the remote address, or the name of the folder.
fn project_name(remote: Option<&str>, folder: &Path) -> String {
    remote
        .map(|url| url.trim_end_matches('/').trim_end_matches(".git"))
        .and_then(|url| url.rsplit(['/', ':']).next())
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .or_else(|| folder.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_names() {
        let folder = Path::new("/home/me/folder");
        assert_eq!(project_name(Some("https://example.org/team/tool.git"), folder), "tool");
        assert_eq!(project_name(Some("git@example.org:tool"), folder), "tool");
        assert_eq!(project_name(None, folder), "folder");
    }
}
