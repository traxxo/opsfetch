//! The machine opsfetch runs on: system, hardware and desktop.
//!
//! A value that cannot be found is left out. Nothing here needs root or a network.

mod linux;
mod macos;
mod packages;
pub mod pc;

use serde::Serialize;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Default, Serialize)]
pub struct OsInfo {
    pub user:        Option<String>,
    pub host:        Option<String>,
    pub name:        String,
    /// Short name of the distribution (`arch`), then those it is based on
    pub ids:         Vec<String>,
    pub arch:        &'static str,
    pub kernel:      Option<String>,
    pub machine:     Option<String>,
    pub uptime_secs: Option<u64>,
    pub packages:    Vec<PackageCount>,
    pub shell:       Option<String>,
    pub terminal:    Option<String>,
    pub locale:      Option<String>,
    pub desktop:     Option<String>,
    pub window_manager: Option<String>,
    /// `wayland`, `x11` or `tty`
    pub session:     Option<String>,
    pub theme:       Option<String>,
    pub icons:       Option<String>,
    pub font:        Option<String>,
    pub displays:    Vec<String>,
    pub cpu:         Option<CpuInfo>,
    pub gpus:        Vec<String>,
    pub memory:      Option<Usage>,
    pub swap:        Option<Usage>,
    /// The file system that holds the system
    pub disk:        Option<Usage>,
    pub battery:     Option<Battery>,
}

#[derive(Debug, Serialize)]
pub struct PackageCount {
    pub manager: &'static str,
    pub count:   usize,
}

#[derive(Debug, Serialize)]
pub struct CpuInfo {
    pub model:   String,
    pub threads: usize,
    pub max_mhz: Option<u64>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Usage {
    pub used_mib:  u64,
    pub total_mib: u64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Battery {
    pub percent: u8,
    pub status:  String,
}

pub fn collect() -> OsInfo {
    let mut info = if cfg!(target_os = "macos") { macos::collect() } else { linux::collect() };
    if info.name.is_empty() {
        info.name = std::env::consts::OS.to_string();
    }
    info.arch     = std::env::consts::ARCH;
    info.user     = env("USER").or_else(|| env("LOGNAME")).or_else(|| env("USERNAME")).or_else(|| run("id", &["-un"]));
    info.shell    = env("SHELL").map(|path| shell(&path));
    info.locale   = env("LC_ALL").or_else(|| env("LANG"));
    info.packages = packages::collect();
    info
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// An environment variable that is set and not empty.
fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// Trimmed content of a small file, also without the zero byte of device tree files.
fn read(path: impl AsRef<Path>) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\0');
    (!text.is_empty()).then(|| text.to_string())
}

/// Output of a program, or None if it is missing, fails or says nothing.
fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !text.is_empty()).then_some(text)
}

/// `/usr/bin/zsh` → `zsh 5.9`
fn shell(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path).to_string();
    // Others, such as dash, do not know --version
    if !["bash", "zsh", "fish", "nu", "elvish", "xonsh"].contains(&name.as_str()) {
        return name;
    }
    match run(path, &["--version"]).as_deref().and_then(version) {
        Some(version) => format!("{name} {version}"),
        None          => name,
    }
}

/// The first word that looks like a version: `zsh 5.9 (x86_64)` → `5.9`
fn version(text: &str) -> Option<String> {
    text.split_whitespace()
        .find(|word| word.starts_with(|c: char| c.is_ascii_digit()) && word.contains('.'))
        .map(|word| word.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>())
        .map(|word| word.trim_end_matches('.').to_string())
}

/// Space on the file system of `path`.
fn disk(path: &str) -> Option<Usage> {
    parse_df(&run("df", &["-kP", path])?)
}

fn parse_df(text: &str) -> Option<Usage> {
    // The name of the device may contain spaces, so count from the percent sign
    let words: Vec<&str> = text.lines().nth(1)?.split_whitespace().collect();
    let percent = words.iter().position(|w| w.ends_with('%'))?;
    let kib = |back: usize| words.get(percent.checked_sub(back)?)?.parse::<u64>().ok();
    // Like df itself: blocks reserved for root count as neither used nor free
    let (used, free) = (kib(2)?, kib(1)?);
    Some(Usage { used_mib: used / 1024, total_mib: (used + free) / 1024 })
}

/// Shorten the marketing text in a processor name.
fn clean_cpu(model: &str) -> String {
    let model = model.replace("(R)", "").replace("(TM)", "").replace("(tm)", "");
    let model = model.split(" @ ").next().unwrap_or_default();
    let model = model.split(" with Radeon").next().and_then(|m| m.split(" w/ Radeon").next()).unwrap_or_default();
    model.split_whitespace()
        .filter(|word| *word != "CPU" && *word != "Processor" && !word.ends_with("-Core"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(version("zsh 5.9.3 (x86_64-pc-linux-gnu)").as_deref(), Some("5.9.3"));
        assert_eq!(version("GNU bash, version 5.3.9(1)-release (x86_64)").as_deref(), Some("5.3.9"));
        assert_eq!(version("fish, version 4.1.2").as_deref(), Some("4.1.2"));
        assert_eq!(version("no number"), None);
    }

    #[test]
    fn disk_space() {
        let text = "Filesystem 1024-blocks Used Available Capacity Mounted on\nmap auto home 9999999 2097152 1048576 67% /";
        assert_eq!(parse_df(text), Some(Usage { used_mib: 2048, total_mib: 3072 }));
        assert_eq!(parse_df("df: nothing"), None);
    }

    #[test]
    fn processor_names() {
        assert_eq!(clean_cpu("AMD Ryzen 5 2600X Six-Core Processor"), "AMD Ryzen 5 2600X");
        assert_eq!(clean_cpu("Intel(R) Core(TM) i7-8550U CPU @ 1.80GHz"), "Intel Core i7-8550U");
        assert_eq!(clean_cpu("AMD Ryzen 7 7840U w/ Radeon 780M Graphics"), "AMD Ryzen 7 7840U");
    }
}
