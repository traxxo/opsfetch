use super::TerraformInfo;
use ignore::WalkBuilder;
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

static PROVIDER_RE: LazyLock<Regex> = LazyLock::new(|| {
    // Matches: source = "hashicorp/aws" or "registry.terraform.io/hashicorp/azurerm"
    Regex::new(r#"source\s*=\s*"(?:[^"]+/)([a-z][a-z0-9_-]+)""#).unwrap()
});

static MODULE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)^\s*module\s+"[^"]*"\s*\{"#).unwrap()
});

pub fn collect(root: &Path) -> Option<TerraformInfo> {
    let mut tf_file_count = 0usize;
    let mut providers: Vec<String> = Vec::new();
    let mut module_count = 0usize;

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
        if path.extension().and_then(|e| e.to_str()) != Some("tf") {
            continue;
        }
        tf_file_count += 1;

        if let Ok(content) = std::fs::read_to_string(path) {
            for caps in PROVIDER_RE.captures_iter(&content) {
                let provider = caps[1].to_string();
                if !providers.contains(&provider) {
                    providers.push(provider);
                }
            }
            module_count += MODULE_RE.find_iter(&content).count();
        }
    }

    if tf_file_count == 0 {
        return None;
    }

    Some(TerraformInfo { tf_file_count, providers, module_count })
}
