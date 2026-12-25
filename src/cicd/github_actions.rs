use super::{CicdInfo, WorkflowInfo};
use ignore::WalkBuilder;
use std::path::Path;

/// Tools that look for leaked secrets, by how a workflow calls them.
const SECRET_SCANNERS: &[&str] = &["gitleaks", "trufflehog", "ggshield", "detect-secrets", "secret-scanning"];

pub fn collect(root: &Path) -> CicdInfo {
    let workflows_dir = root.join(".github").join("workflows");
    if !workflows_dir.is_dir() {
        return CicdInfo::default();
    }

    let mut workflows = Vec::new();

    let walker = WalkBuilder::new(&workflows_dir)
        .hidden(false)
        .git_ignore(false) // don't skip anything in this specific dir
        .follow_links(false)
        .build();

    for entry in walker.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "yml" && ext != "yaml" {
            continue;
        }

        let Ok(content) = std::fs::read_to_string(path) else { continue };

        let name = extract_workflow_name(&content)
            .or_else(|| {
                path.file_stem().and_then(|s| s.to_str()).map(|s| s.to_string())
            })
            .unwrap_or_else(|| "unknown".to_string());

        let has_codeql = content.contains("github/codeql-action");
        let has_secret_scanning = SECRET_SCANNERS.iter().any(|tool| content.contains(tool));

        workflows.push(WorkflowInfo { name, has_codeql, has_secret_scanning });
    }

    workflows.sort_by(|a, b| a.name.cmp(&b.name));
    CicdInfo { workflows }
}

fn extract_workflow_name(content: &str) -> Option<String> {
    use yaml_rust2::YamlLoader;
    let docs = YamlLoader::load_from_str(content).ok()?;
    let doc = docs.first()?;
    doc["name"].as_str().map(|s| s.to_string())
}
