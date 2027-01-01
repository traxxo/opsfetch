//! Lines per programming language.

use crate::{loc::{count_non_blank_lines, LocCategory, LocInfo}, walk::RepoFile};
use std::collections::HashMap;
use std::path::Path;

#[derive(Default)]
pub struct Files {
    pub languages: LocInfo,
    pub count:     usize,
    pub bytes:     u64,
}

struct Language {
    name:  &'static str,
    color: (u8, u8, u8),
    /// File extensions, or full names for files like `Makefile`
    files: &'static [&'static str],
}

const fn lang(name: &'static str, rgb: u32, files: &'static [&'static str]) -> Language {
    Language { name, color: ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8), files }
}

/// Code only. Text and data such as Markdown, JSON and TOML would hide it.
/// Colours are close to those on GitHub, but lighter where they are unreadable on black.
const LANGUAGES: &[Language] = &[
    lang("Astro",       0xFF5A03, &["astro"]),
    lang("C",           0x8A9BB0, &["c", "h"]),
    lang("C#",          0x3FA02B, &["cs"]),
    lang("C++",         0xF34B7D, &["cpp", "cc", "cxx", "hpp", "hh", "hxx"]),
    lang("Clojure",     0xDB5855, &["clj", "cljs", "cljc"]),
    lang("CSS",         0x8A5CC2, &["css"]),
    lang("Dart",        0x00B4AB, &["dart"]),
    lang("Dockerfile",  0x2DBEE6, &["Dockerfile", "Containerfile", "dockerfile"]),
    lang("Elixir",      0x9B6FB0, &["ex", "exs"]),
    lang("Erlang",      0xB83998, &["erl", "hrl"]),
    lang("F#",          0xB845FC, &["fs", "fsx"]),
    lang("Go",          0x00ADD8, &["go"]),
    lang("Groovy",      0x4298B8, &["groovy", "gradle", "Jenkinsfile"]),
    lang("Haskell",     0x8F7FB8, &["hs"]),
    lang("HCL",         0x9061E8, &["tf", "tfvars", "hcl"]),
    lang("HTML",        0xE34C26, &["html", "htm"]),
    lang("Java",        0xB07219, &["java"]),
    lang("JavaScript",  0xF1E05A, &["js", "jsx", "mjs", "cjs"]),
    lang("Julia",       0xA270BA, &["jl"]),
    lang("Jupyter",     0xDA5B0B, &["ipynb"]),
    lang("Kotlin",      0xA97BFF, &["kt", "kts"]),
    lang("Lua",         0x5C6BFF, &["lua"]),
    lang("Makefile",    0x6DA32F, &["Makefile", "makefile", "GNUmakefile", "mk"]),
    lang("Nix",         0x7E7EFF, &["nix"]),
    lang("OCaml",       0xEF7A08, &["ml", "mli"]),
    lang("Perl",        0x3FA9C9, &["pl", "pm"]),
    lang("PHP",         0x7A86C8, &["php"]),
    lang("PowerShell",  0x3A7BD5, &["ps1", "psm1"]),
    lang("Python",      0xFFD43B, &["py", "pyi"]),
    lang("R",           0x198CE7, &["r", "R"]),
    lang("Ruby",        0xCC342D, &["rb", "Rakefile", "Gemfile"]),
    lang("Rust",        0xDEA584, &["rs"]),
    lang("Scala",       0xDC322F, &["scala", "sc"]),
    lang("SCSS",        0xC6538C, &["scss", "sass", "less"]),
    lang("Shell",       0x89E051, &["sh", "bash", "zsh", "fish"]),
    lang("SQL",         0xE38C00, &["sql"]),
    lang("Svelte",      0xFF3E00, &["svelte"]),
    lang("Swift",       0xF05138, &["swift"]),
    lang("TypeScript",  0x3178C6, &["ts", "tsx", "mts", "cts"]),
    lang("Vue",         0x41B883, &["vue"]),
    lang("YAML",        0x888888, &["yaml", "yml"]),
    lang("Zig",         0xEC915C, &["zig"]),
];

pub fn collect(root: &Path) -> Files {
    let mut files  = Files::default();
    let mut counts: HashMap<&'static str, LocCategory> = HashMap::new();

    for file in crate::walk::files(root) {
        files.count += 1;
        files.bytes += file.path.metadata().map_or(0, |m| m.len());
        let Some(language) = detect(&file) else { continue };
        let loc = count_non_blank_lines(&file.path);
        if loc > 0 {
            counts.entry(language.name)
                .or_insert(LocCategory { name: language.name, loc: 0, color: language.color })
                .loc += loc;
        }
    }

    let mut categories: Vec<LocCategory> = counts.into_values().collect();
    categories.sort_by_key(|c| (std::cmp::Reverse(c.loc), c.name));
    files.languages = LocInfo { total_loc: categories.iter().map(|c| c.loc).sum(), categories };
    files
}

fn detect(file: &RepoFile) -> Option<&'static Language> {
    // Written by a program, and lock files are no code
    let generated = [".min.js", ".min.css", "-lock.yaml", "-lock.yml"];
    if generated.iter().any(|end| file.name.ends_with(end)) {
        return None;
    }
    let key = if file.is_dockerfile() {
        "Dockerfile"
    } else if file.ext.is_empty() {
        &file.name
    } else {
        &file.ext
    };
    LANGUAGES.iter().find(|language| language.files.contains(&key))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn language(path: &str) -> Option<&'static str> {
        let path = Path::new(path);
        let file = RepoFile {
            path: path.to_path_buf(),
            rel:  path.to_string_lossy().into_owned(),
            name: path.file_name().unwrap().to_string_lossy().into_owned(),
            ext:  path.extension().unwrap_or_default().to_string_lossy().into_owned(),
        };
        detect(&file).map(|l| l.name)
    }

    #[test]
    fn languages_by_file_name() {
        assert_eq!(language("src/main.rs"), Some("Rust"));
        assert_eq!(language("web/app.tsx"), Some("TypeScript"));
        assert_eq!(language("Makefile"), Some("Makefile"));
        assert_eq!(language("app/Dockerfile.prod"), Some("Dockerfile"));
        assert_eq!(language("web/jquery.min.js"), None);
        assert_eq!(language("pnpm-lock.yaml"), None);
        assert_eq!(language("README.md"), None);
        // A file that is only called like an extension
        assert_eq!(language("LICENSE"), None);
    }

    #[test]
    fn no_file_type_belongs_to_two_languages() {
        let mut seen = std::collections::HashSet::new();
        assert!(LANGUAGES.iter().flat_map(|l| l.files).all(|file| seen.insert(file)));
    }
}
