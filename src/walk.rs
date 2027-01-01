//! The one file walker that all collectors share.

use ignore::WalkBuilder;
use std::path::{Path, PathBuf};

/// Folders with downloaded or internal files that say nothing about the repository.
const SKIPPED_DIRS: &[&str] = &[".git", ".terraform", "node_modules"];

pub struct RepoFile {
    pub path: PathBuf,
    /// Path below the scanned folder, with `/` between the parts
    pub rel:  String,
    pub name: String,
    /// Extension without the dot, empty if there is none
    pub ext:  String,
}

impl RepoFile {
    fn new(root: &Path, path: PathBuf) -> Self {
        let rel = path.strip_prefix(root).unwrap_or(&path)
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let ext  = path.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
        Self { path, rel, name, ext }
    }

    pub fn is_yaml(&self) -> bool {
        self.ext == "yaml" || self.ext == "yml"
    }

    pub fn is_helm_chart(&self) -> bool {
        self.name == "Chart.yaml" || self.name == "Chart.yml"
    }

    pub fn is_dockerfile(&self) -> bool {
        self.name == "Dockerfile"
            || self.name == "Containerfile"
            || self.name.starts_with("Dockerfile.")
            || self.ext == "Dockerfile"
            || self.ext == "dockerfile"
    }

    /// `compose.yaml`, `docker-compose.yml` and variants like `docker-compose.prod.yml`.
    pub fn is_compose(&self) -> bool {
        let stem = self.name.strip_prefix("docker-").unwrap_or(&self.name);
        self.is_yaml() && stem.starts_with("compose.")
    }

    /// Names of the folders above the file, below the scanned folder.
    pub fn dirs(&self) -> Vec<&str> {
        let mut parts: Vec<&str> = self.rel.split('/').collect();
        parts.pop();
        parts
    }

    pub fn read(&self) -> Option<String> {
        std::fs::read_to_string(&self.path).ok()
    }
}

/// Whether a folder is another worktree of a repository, so a second copy of its files.
/// A submodule also has a `.git` file, but that one points to `modules`.
fn is_worktree(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join(".git"))
        .is_ok_and(|link| link.starts_with("gitdir:") && link.contains("/worktrees/"))
}

/// All regular files below `root` that git does not ignore, sorted by path.
pub fn files(root: &Path) -> impl Iterator<Item = RepoFile> + '_ {
    WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(true)
        .follow_links(false)
        .sort_by_file_name(|a, b| a.cmp(b))
        .filter_entry(|e| {
            e.depth() == 0
                || !(SKIPPED_DIRS.iter().any(|dir| e.file_name() == *dir) || is_worktree(e.path()))
        })
        .build()
        .flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
        .map(move |e| RepoFile::new(root, e.into_path()))
}
