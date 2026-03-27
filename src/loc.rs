use ignore::WalkBuilder;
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
            // Official brand / logo colours
            Self::Terraform     => (123,  66, 188),  // HashiCorp purple
            Self::Ansible       => (238,   0,   0),  // Ansible red
            Self::Docker        => ( 36, 150, 237),  // Docker blue
            Self::GitHubActions => ( 32, 136, 255),  // Actions blue
            Self::Kubernetes    => ( 50, 108, 229),  // K8s blue
            Self::Helm          => ( 15,  22, 137),  // Helm navy
            Self::Shell         => ( 78, 170,  37),  // Bash green
            Self::Python        => ( 55, 118, 171),  // Python blue
            Self::Yaml          => (136, 136, 136),  // neutral grey
        }
    }
}

pub fn collect(root: &Path) -> LocInfo {
    let mut counts: HashMap<ToolKind, usize> = HashMap::new();

    let walker = WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(true)
        .follow_links(false)
        .build();

    for entry in walker.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(kind) = categorize(path) else { continue };
        let loc = count_non_blank_lines(path);
        if loc > 0 {
            *counts.entry(kind).or_insert(0) += loc;
        }
    }

    let total_loc: usize = counts.values().sum();
    let mut categories: Vec<LocCategory> = counts
        .into_iter()
        .map(|(kind, loc)| LocCategory { name: kind.name(), loc, color: kind.color() })
        .collect();

    // Sort largest first for the bar
    categories.sort_by(|a, b| b.loc.cmp(&a.loc));

    LocInfo { categories, total_loc }
}

/// Assign a file to a tool category.
/// Returns None for files we don't track (Rust source, Markdown, etc.).
fn categorize(path: &Path) -> Option<ToolKind> {
    let file_name = path.file_name()?.to_str()?;
    let ext       = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let path_str  = path.to_string_lossy();

    // ── GitHub Actions ─────────────────────────────────────────────────────
    if (path_str.contains("/.github/workflows/") || path_str.contains("\\.github\\workflows\\"))
        && (ext == "yml" || ext == "yaml")
    {
        return Some(ToolKind::GitHubActions);
    }

    // ── Dockerfile ─────────────────────────────────────────────────────────
    if file_name == "Dockerfile"
        || file_name.starts_with("Dockerfile.")
        || file_name.starts_with("dockerfile")
    {
        return Some(ToolKind::Docker);
    }

    // ── Docker Compose ─────────────────────────────────────────────────────
    if file_name == "docker-compose.yml"
        || file_name == "docker-compose.yaml"
        || file_name == "compose.yml"
        || file_name == "compose.yaml"
        || file_name.starts_with("docker-compose.")
    {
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
    // For remaining YAML, peek content: if it has apiVersion: → Kubernetes
    if ext == "yml" || ext == "yaml" {
        if is_kubernetes_manifest(path) {
            return Some(ToolKind::Kubernetes);
        }
        return Some(ToolKind::Yaml);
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

/// Peek the first 30 lines for `apiVersion:` — the clearest Kubernetes signal.
fn is_kubernetes_manifest(path: &Path) -> bool {
    let Ok(content) = std::fs::read_to_string(path) else { return false };
    let mut has_api_version = false;
    let mut has_kind = false;
    for line in content.lines().take(30) {
        let trimmed = line.trim_start();
        if trimmed.starts_with("apiVersion:") {
            has_api_version = true;
        }
        if trimmed.starts_with("kind:") {
            has_kind = true;
        }
        if has_api_version && has_kind {
            return true;
        }
    }
    false
}

fn count_non_blank_lines(path: &Path) -> usize {
    std::fs::read_to_string(path)
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0)
}
