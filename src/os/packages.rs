//! Counts installed packages, from the files of each package manager where possible.

use super::{env, run, PackageCount};
use std::path::{Path, PathBuf};

pub fn collect() -> Vec<PackageCount> {
    let home = PathBuf::from(env("HOME").unwrap_or_default());
    let brew = ["/opt/homebrew", "/usr/local", "/home/linuxbrew/.linuxbrew"];
    let counts = [
        ("pacman",  dirs("/var/lib/pacman/local")),
        ("dpkg",    lines("/var/lib/dpkg/status", |l| l == "Status: install ok installed")),
        ("rpm",     rpm()),
        ("apk",     lines("/lib/apk/db/installed", |l| l.starts_with("P:"))),
        ("portage", subdirs("/var/db/pkg").iter().map(dirs).sum()),
        ("nix",     nix()),
        ("flatpak", dirs("/var/lib/flatpak/app") + dirs(home.join(".local/share/flatpak/app"))),
        // Every snap has a folder there, next to `bin`
        ("snap",    dirs("/snap").saturating_sub(1)),
        ("brew",    brew.iter().map(|b| dirs(format!("{b}/Cellar")) + dirs(format!("{b}/Caskroom"))).sum()),
    ];
    counts.into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(manager, count)| PackageCount { manager, count })
        .collect()
}

fn subdirs(path: impl AsRef<Path>) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(path) else { return Vec::new() };
    entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect()
}

fn dirs(path: impl AsRef<Path>) -> usize {
    subdirs(path).len()
}

fn lines(path: &str, wanted: impl Fn(&str) -> bool) -> usize {
    let Ok(bytes) = std::fs::read(path) else { return 0 };
    String::from_utf8_lossy(&bytes).lines().filter(|l| wanted(l)).count()
}

fn rpm() -> usize {
    // Other systems may have the program, but not its database
    let has_db = ["/var/lib/rpm", "/usr/lib/sysimage/rpm"].iter().any(|dir| {
        ["rpmdb.sqlite", "Packages", "Packages.db"].iter().any(|file| Path::new(dir).join(file).exists())
    });
    if has_db { output_lines("rpm", &["-qa"]) } else { 0 }
}

fn nix() -> usize {
    let system = "/run/current-system/sw";
    if Path::new(system).exists() { output_lines("nix-store", &["-q", "--requisites", system]) } else { 0 }
}

fn output_lines(program: &str, args: &[&str]) -> usize {
    run(program, args).map_or(0, |text| text.lines().count())
}
