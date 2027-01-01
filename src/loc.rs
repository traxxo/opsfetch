use crate::walk::RepoFile;
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Default, Clone, Serialize)]
pub struct LocInfo {
    pub categories: Vec<LocCategory>,
    pub total_loc: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocCategory {
    pub name: &'static str,
    pub loc: usize,
    pub color: (u8, u8, u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ToolKind {
    Terraform,
    Ansible,
    Docker,
    GitHubActions,
    Kubernetes,
    Helm,
    Shell,
    Python,
    Yaml,
}

impl ToolKind {
    fn name(self) -> &'static str {
        match self {
            Self::Terraform     => "Terraform",
            Self::Ansible       => "Ansible",
            Self::Docker        => "Docker",
            Self::GitHubActions => "GitHub Actions",
            Self::Kubernetes    => "Kubernetes",
            Self::Helm          => "Helm",
            Self::Shell         => "Shell",
            Self::Python        => "Python",
            Self::Yaml          => "YAML",
        }
    }

    fn color(self) -> (u8, u8, u8) {
        match self {
            // Close to the brand colours, but easy to tell apart
            Self::Terraform     => (144,  97, 232),  // Terraform purple
            Self::Ansible       => (238,  50,  50),  // Ansible red
            Self::Docker        => ( 45, 190, 230),  // Docker cyan
            Self::GitHubActions => ( 63, 185,  80),  // Actions green
            Self::Kubernetes    => ( 50, 108, 229),  // Kubernetes blue
            Self::Helm          => (240, 130,  60),  // orange, the Helm navy is unreadable on black
            Self::Shell         => (160, 210,  90),  // light green
            Self::Python        => (255, 212,  59),  // Python yellow
            Self::Yaml          => (136, 136, 136),  // neutral grey
        }
    }
}

pub fn collect(root: &Path) -> LocInfo {
    let mut counts: HashMap<ToolKind, usize> = HashMap::new();

    for file in crate::walk::files(root) {
        let Some(kind) = categorize(&file) else { continue };
        let loc = count_non_blank_lines(&file.path);
        if loc > 0 {
            *counts.entry(kind).or_insert(0) += loc;
        }
    }

    let total_loc: usize = counts.values().sum();
    let mut categories: Vec<LocCategory> = counts
        .into_iter()
        .map(|(kind, loc)| LocCategory { name: kind.name(), loc, color: kind.color() })
        .collect();

    // Largest first for the bar, by name where equal
    categories.sort_by_key(|c| (std::cmp::Reverse(c.loc), c.name));

    LocInfo { categories, total_loc }
}

/// Assign a file to a tool category.
/// Returns None for files we don't track (Rust source, Markdown, etc.).
fn categorize(file: &RepoFile) -> Option<ToolKind> {
    let path      = file.path.as_path();
    let file_name = file.name.as_str();
    let ext       = file.ext.as_str();
    // Only folders inside the repository count, not where it lies on disk
    let path_str  = format!("/{}", file.rel);

    // ── GitHub Actions ─────────────────────────────────────────────────────
    if path_str.contains("/.github/workflows/") && file.is_yaml() {
        return Some(ToolKind::GitHubActions);
    }

    // ── Docker ─────────────────────────────────────────────────────────────
    if file.is_dockerfile() || file.is_compose() {
        return Some(ToolKind::Docker);
    }

    // ── Terraform / OpenTofu ───────────────────────────────────────────────
    if ext == "tf" || ext == "tfvars" || ext == "hcl" {
        return Some(ToolKind::Terraform);
    }

    // ── Helm ───────────────────────────────────────────────────────────────
    // Chart.yaml is the canonical Helm marker
    if file_name == "Chart.yaml" || file_name == "Chart.yml" {
        return Some(ToolKind::Helm);
    }
    // *.yaml inside a templates/ dir that lives next to a Chart.yaml
    if (ext == "yaml" || ext == "yml" || ext == "tpl") && path_str.contains("/templates/") {
        if let Some(templates_parent) = templates_parent(path) {
            if templates_parent.join("Chart.yaml").exists()
                || templates_parent.join("Chart.yml").exists()
            {
                return Some(ToolKind::Helm);
            }
        }
    }
    // values.yaml / values-*.yaml at the same level as a Chart.yaml
    if (file_name == "values.yaml" || file_name == "values.yml"
        || file_name.starts_with("values-"))
        && !ext.is_empty()
    {
        if let Some(parent) = path.parent() {
            if parent.join("Chart.yaml").exists() || parent.join("Chart.yml").exists() {
                return Some(ToolKind::Helm);
            }
        }
    }

    // ── Ansible ────────────────────────────────────────────────────────────
    if file_name == "ansible.cfg" {
        return Some(ToolKind::Ansible);
    }
    if (ext == "yml" || ext == "yaml")
        && (path_str.contains("/roles/")
            || path_str.contains("/playbooks/")
            || file_name == "site.yml"
            || file_name == "site.yaml")
    {
        return Some(ToolKind::Ansible);
    }

    // ── Shell ───────────────────────────────────────────────────────────────
    if ext == "sh" || ext == "bash" || ext == "zsh" || ext == "fish" {
        return Some(ToolKind::Shell);
    }

    // ── Python ──────────────────────────────────────────────────────────────
    if ext == "py" {
        return Some(ToolKind::Python);
    }

    // ── YAML / Kubernetes ───────────────────────────────────────────────────
    // Remaining YAML is Kubernetes if it holds at least one resource
    if file.is_yaml() {
        let is_k8s = file.read().is_some_and(|c| !crate::manifest::resources(&c).is_empty());
        return Some(if is_k8s { ToolKind::Kubernetes } else { ToolKind::Yaml });
    }

    None
}

/// Return the parent directory of the first `templates` component in the path.
fn templates_parent(path: &Path) -> Option<std::path::PathBuf> {
    let mut buf = std::path::PathBuf::new();
    for component in path.components() {
        if component.as_os_str() == "templates" {
            return Some(buf);
        }
        buf.push(component);
    }
    None
}

pub(crate) fn count_non_blank_lines(path: &Path) -> usize {
    std::fs::read_to_string(path)
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0)
}
