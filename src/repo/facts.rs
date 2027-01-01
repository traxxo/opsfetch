//! License, description and direct dependencies, from the files at the top of the repository.

use super::DependencyCount;
use std::path::Path;

/// Words that all have to be in the text → SPDX name. The first match wins.
const LICENSES: &[(&[&str], &str)] = &[
    (&["permission is hereby granted, free of charge", "without restriction"], "MIT"),
    (&["apache license", "version 2.0"], "Apache-2.0"),
    (&["mozilla public license", "2.0"], "MPL-2.0"),
    (&["redistribution and use in source and binary forms", "neither the name"], "BSD-3-Clause"),
    (&["redistribution and use in source and binary forms"], "BSD-2-Clause"),
    (&["permission to use, copy, modify, and/or distribute this software"], "ISC"),
    (&["this is free and unencumbered software released into the public domain"], "Unlicense"),
    (&["boost software license"], "BSL-1.0"),
    (&["cc0 1.0 universal"], "CC0-1.0"),
    (&["european union public licence", "1.2"], "EUPL-1.2"),
];

pub fn licenses(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root) else { return Vec::new() };
    let mut found: Vec<String> = entries.flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| {
            let name  = entry.file_name().to_string_lossy().into_owned();
            let upper = name.to_uppercase();
            if !["LICENSE", "LICENCE", "COPYING", "UNLICENSE"].iter().any(|start| upper.starts_with(start)) {
                return None;
            }
            let text = std::fs::read_to_string(entry.path()).ok()?;
            Some(license_name(&text).unwrap_or_else(|| format!("see {name}")))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

fn license_name(text: &str) -> Option<String> {
    // Line breaks differ between copies of the same text
    let text  = text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let title: String = text.chars().take(200).collect();
    // The GNU licenses mention each other, so only the title counts
    for (words, name) in [("gnu affero general public", "AGPL"), ("gnu lesser general public", "LGPL"), ("gnu general public", "GPL")] {
        if title.contains(words) {
            let version = title.split("version ").nth(1)?.split([' ', ',']).next()?;
            return Some(format!("{name}-{version}{}", if version.contains('.') { "" } else { ".0" }));
        }
    }
    LICENSES.iter()
        .find(|(words, _)| words.iter().all(|word| text.contains(word)))
        .map(|(_, name)| name.to_string())
}

/// What the project says about itself in the file of its package manager.
pub fn description(root: &Path) -> Option<String> {
    let read = |file: &str| std::fs::read_to_string(root.join(file)).ok();
    let toml = |file: &str, table: &str| -> Option<String> {
        let manifest: toml::Table = read(file)?.parse().ok()?;
        Some(manifest.get(table)?.get("description")?.as_str()?.to_string())
    };
    let npm = || -> Option<String> {
        let manifest: serde_json::Value = serde_json::from_str(&read("package.json")?).ok()?;
        Some(manifest["description"].as_str()?.to_string())
    };
    toml("Cargo.toml", "package").or_else(npm).or_else(|| toml("pyproject.toml", "project"))
        .map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|text| !text.is_empty())
}

pub fn dependencies(root: &Path) -> Vec<DependencyCount> {
    let count = |manager, file: &str, parse: fn(&str) -> Option<usize>| {
        let text = std::fs::read_to_string(root.join(file)).ok()?;
        parse(&text).filter(|count| *count > 0).map(|count| DependencyCount { manager, count })
    };
    [
        count("Cargo", "Cargo.toml",     cargo),
        count("npm",   "package.json",   npm),
        count("Go",    "go.mod",         go),
        count("Python", "pyproject.toml", python).or_else(|| count("Python", "requirements.txt", requirements)),
    ].into_iter().flatten().collect()
}

fn cargo(text: &str) -> Option<usize> {
    let manifest: toml::Table = text.parse().ok()?;
    let len = |table: Option<&toml::Value>| table.and_then(|t| t.get("dependencies")?.as_table()).map_or(0, |t| t.len());
    let own = manifest.get("dependencies").and_then(toml::Value::as_table).map_or(0, |t| t.len());
    // The members of a workspace mostly use its list
    Some(own.max(len(manifest.get("workspace"))))
}

fn npm(text: &str) -> Option<usize> {
    let manifest: serde_json::Value = serde_json::from_str(text).ok()?;
    Some(manifest["dependencies"].as_object().map_or(0, |d| d.len()))
}

fn go(text: &str) -> Option<usize> {
    let mut in_block = false;
    Some(text.lines().map(str::trim).filter(|line| {
        if *line == "require (" { in_block = true; return false; }
        if *line == ")"         { in_block = false; }
        (in_block || line.starts_with("require ")) && !line.is_empty() && !line.starts_with("//") && !line.ends_with("// indirect")
    }).count())
}

fn python(text: &str) -> Option<usize> {
    let manifest: toml::Table = text.parse().ok()?;
    Some(manifest.get("project")?.get("dependencies")?.as_array()?.len())
}

fn requirements(text: &str) -> Option<usize> {
    Some(text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(['#', '-'])).count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn license_texts() {
        let name = |text| license_name(text);
        assert_eq!(name(include_str!("../../LICENSE")).as_deref(), Some("MIT"));
        assert_eq!(name("GNU GENERAL PUBLIC LICENSE\n   Version 3, 29 June 2007").as_deref(), Some("GPL-3.0"));
        assert_eq!(name("GNU LESSER GENERAL PUBLIC LICENSE\n Version 2.1, February 1999").as_deref(), Some("LGPL-2.1"));
        assert_eq!(name("GNU AFFERO GENERAL PUBLIC LICENSE Version 3, 19 November 2007 ... GNU General Public License").as_deref(), Some("AGPL-3.0"));
        assert_eq!(name("All rights reserved."), None);
    }

    #[test]
    fn direct_dependencies() {
        assert_eq!(cargo("[dependencies]\na = \"1\"\nb = { version = \"1\" }\n[dev-dependencies]\nc = \"1\""), Some(2));
        assert_eq!(cargo("[workspace.dependencies]\na = \"1\""), Some(1));
        assert_eq!(npm(r#"{"dependencies":{"a":"1"},"devDependencies":{"b":"1"}}"#), Some(1));
        assert_eq!(go("module x\n\nrequire one v1\n\nrequire (\n\ttwo v1\n\tthree v1 // indirect\n)\n"), Some(2));
        assert_eq!(python("[project]\ndependencies = [\"a\", \"b\"]"), Some(2));
        assert_eq!(requirements("# x\n-r base.txt\na==1\n\nb"), Some(2));
    }
}
