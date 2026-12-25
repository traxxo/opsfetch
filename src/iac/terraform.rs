use super::TerraformInfo;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

static REQUIRED_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"required_providers\s*\{").unwrap()
});

// An entry of required_providers: aws = { source = "hashicorp/aws" ... }
static SOURCE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"([A-Za-z0-9_-]+)\s*=\s*\{[^{}]*?source\s*=\s*"(?:[^"]*/)?([^"/]+)""#).unwrap()
});

static PROVIDER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)^\s*provider\s+"([^"]+)"\s*\{"#).unwrap()
});

static MODULE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)^\s*module\s+"[^"]*"\s*\{"#).unwrap()
});

static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^\s*(?:#|//).*$").unwrap()
});

pub fn collect(root: &Path) -> Option<TerraformInfo> {
    let mut tf_file_count = 0usize;
    let mut module_count  = 0usize;
    // Local name → name in the registry
    let mut required: BTreeMap<String, String> = BTreeMap::new();
    let mut configured: BTreeSet<String> = BTreeSet::new();

    for file in crate::walk::files(root).filter(|f| f.ext == "tf") {
        tf_file_count += 1;
        let Some(content) = file.read() else { continue };
        let content = COMMENT_RE.replace_all(&content, "");

        module_count += MODULE_RE.find_iter(&content).count();
        configured.extend(PROVIDER_RE.captures_iter(&content).map(|c| c[1].to_string()));
        for start in REQUIRED_RE.find_iter(&content) {
            let block = until_closing_brace(&content[start.end()..]);
            required.extend(SOURCE_RE.captures_iter(block).map(|c| (c[1].to_string(), c[2].to_string())));
        }
    }

    if tf_file_count == 0 {
        return None;
    }

    configured.retain(|name| !required.contains_key(name));
    configured.extend(required.into_values());

    Some(TerraformInfo { tf_file_count, providers: configured.into_iter().collect(), module_count })
}

/// The rest of a block whose opening brace has already been read.
fn until_closing_brace(s: &str) -> &str {
    let mut depth = 1usize;
    for (i, ch) in s.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth -= 1,
            _   => {}
        }
        if depth == 0 {
            return &s[..i];
        }
    }
    s
}
