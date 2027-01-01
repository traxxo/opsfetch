//! Linux: reads /proc, /sys and a few settings files.

use super::{clean_cpu, disk, env, read, run, Battery, CpuInfo, OsInfo, Usage};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Values that mainboards report when nobody filled them in.
const DMI_PLACEHOLDERS: &[&str] = &[
    "system product name", "system manufacturer", "system version", "to be filled by o.e.m.",
    "default string", "not applicable", "not specified", "o.e.m.", "none",
];

/// Start of the process name → name to show. The kernel cuts process names after 15 characters.
const TERMINALS: &[(&str, &str)] = &[
    ("ghostty", "Ghostty"), ("kitty", "kitty"), ("alacritty", "Alacritty"), ("wezterm", "WezTerm"),
    ("foot", "foot"), ("konsole", "Konsole"), ("gnome-terminal", "GNOME Terminal"), ("ptyxis", "Ptyxis"),
    ("kgx", "GNOME Console"), ("xfce4-terminal", "Xfce Terminal"), ("tilix", "Tilix"), ("terminator", "Terminator"),
    ("urxvt", "urxvt"), ("xterm", "xterm"), ("rio", "Rio"), ("yakuake", "Yakuake"), ("st", "st"),
    ("code", "VS Code"), ("zellij", "Zellij"), ("tmux", "tmux"), ("screen", "screen"), ("sshd", "SSH"),
];

const WINDOW_MANAGERS: &[(&str, &str)] = &[
    ("Hyprland", "Hyprland"), ("sway", "Sway"), ("niri", "niri"), ("river", "river"), ("wayfire", "Wayfire"),
    ("labwc", "labwc"), ("cosmic-comp", "COSMIC"), ("kwin_wayland", "KWin"), ("kwin_x11", "KWin"),
    ("gnome-shell", "Mutter"), ("i3", "i3"), ("bspwm", "bspwm"), ("awesome", "awesome"), ("dwm", "dwm"),
    ("qtile", "Qtile"), ("xmonad", "xmonad"), ("openbox", "Openbox"), ("fluxbox", "Fluxbox"),
    ("herbstluftwm", "herbstluftwm"), ("xfwm4", "Xfwm4"), ("marco", "Marco"), ("muffin", "Muffin"), ("cinnamon", "Muffin"),
];

pub fn collect() -> OsInfo {
    let release = read("/etc/os-release").or_else(|| read("/usr/lib/os-release"))
        .map(|text| parse_settings(&text)).unwrap_or_default();
    let meminfo = read("/proc/meminfo").map(|text| parse_meminfo(&text)).unwrap_or_default();
    let gtk     = gtk_settings();

    let desktop = env("XDG_CURRENT_DESKTOP").and_then(|d| desktop_name(&d));
    let window_manager = find_window_manager()
        .filter(|wm| desktop.as_ref().is_none_or(|d| !d.eq_ignore_ascii_case(wm)));

    OsInfo {
        host:        read("/proc/sys/kernel/hostname"),
        name:        release.get("PRETTY_NAME").or(release.get("NAME")).cloned().unwrap_or_default(),
        ids:         ["ID", "ID_LIKE"].iter()
            .filter_map(|key| release.get(*key))
            .flat_map(|ids| ids.split_whitespace())
            .map(str::to_string)
            .collect(),
        kernel:      read("/proc/sys/kernel/osrelease"),
        machine:     machine(),
        uptime_secs: read("/proc/uptime").and_then(|t| t.split('.').next()?.parse().ok()),
        terminal:    find_terminal(),
        session:     session(),
        theme:       gtk.get("gtk-theme-name").cloned(),
        icons:       gtk.get("gtk-icon-theme-name").cloned(),
        font:        gtk.get("gtk-font-name").map(|f| f.replace(", ", " ").split_whitespace().collect::<Vec<_>>().join(" ")),
        displays:    displays(),
        cpu:         cpu(),
        gpus:        gpus(&pci_list()).into_iter().map(|(_, name)| name).collect(),
        memory:      usage(&meminfo, "MemTotal", "MemAvailable"),
        swap:        usage(&meminfo, "SwapTotal", "SwapFree"),
        disk:        disk("/"),
        battery:     battery(),
        desktop,
        window_manager,
        ..OsInfo::default()
    }
}

/// Paths of the entries of a folder, sorted.
pub(super) fn entries(dir: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    paths
}

/// `KEY=value` lines, with or without quotes.
fn parse_settings(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_string(), value.trim().trim_matches(['"', '\'']).to_string()))
        .filter(|(_, value)| !value.is_empty())
        .collect()
}

// ── Hardware ──────────────────────────────────────────────────────────────────

pub(super) fn machine() -> Option<String> {
    if let Some(model) = read("/proc/device-tree/model") {
        return Some(model);
    }
    let dmi = |name: &str| {
        read(format!("/sys/devices/virtual/dmi/id/{name}"))
            .filter(|v| !DMI_PLACEHOLDERS.contains(&v.to_ascii_lowercase().as_str()))
    };
    let vendor = dmi("sys_vendor");
    // Lenovo puts the name people know into the version
    let product = if vendor.as_deref() == Some("LENOVO") { dmi("product_version") } else { None };
    match product.or_else(|| dmi("product_name")) {
        Some(product) => Some(with_vendor(vendor, product)),
        None          => dmi("board_name").map(|board| with_vendor(dmi("board_vendor"), board)),
    }
}

fn with_vendor(vendor: Option<String>, name: String) -> String {
    match vendor {
        Some(vendor) => {
            let short = vendor.split([' ', ',']).next().unwrap_or_default();
            if name.to_lowercase().starts_with(&short.to_lowercase()) { name } else { format!("{short} {name}") }
        }
        None => name,
    }
}

pub(super) fn cpu() -> Option<CpuInfo> {
    parse_cpuinfo(&read("/proc/cpuinfo")?, max_mhz())
}

pub(super) fn memory() -> Option<Usage> {
    usage(&parse_meminfo(&read("/proc/meminfo")?), "MemTotal", "MemAvailable")
}

fn parse_cpuinfo(text: &str, max_mhz: Option<u64>) -> Option<CpuInfo> {
    let value = |label: &str| {
        text.lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(key, _)| key.trim() == label)
            .map(|(_, value)| value.trim().to_string())
    };
    let threads = text.lines().filter(|line| line.split(':').next().is_some_and(|k| k.trim() == "processor")).count();
    // Many ARM boards do not name their processor
    let model = value("model name").map_or_else(|| std::env::consts::ARCH.to_string(), |m| clean_cpu(&m));
    (threads > 0).then_some(CpuInfo { model, threads, max_mhz })
}

/// The fastest core counts, as cores can differ.
fn max_mhz() -> Option<u64> {
    entries("/sys/devices/system/cpu/cpufreq").iter()
        .filter_map(|policy| read(policy.join("cpuinfo_max_freq"))?.parse::<u64>().ok())
        .max()
        .map(|khz| khz / 1000)
}

/// The list of PCI devices that comes with pciutils or hwdata. Empty if there is none.
pub(super) fn pci_list() -> String {
    ["/usr/share/hwdata/pci.ids", "/usr/share/misc/pci.ids"].iter()
        .find_map(|path| std::fs::read(path).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

/// Folder and name of the graphics chips on the PCI bus.
pub(super) fn gpus(list: &str) -> Vec<(PathBuf, String)> {
    entries("/sys/bus/pci/devices").into_iter()
        .filter(|dev| read(dev.join("class")).is_some_and(|class| class.starts_with("0x03")))
        .filter_map(|dev| pci_name(list, &dev, "graphics").map(|name| (dev, name)))
        .collect()
}

/// Name of a PCI device. `kind` stands in for a device that is not on the list.
pub(super) fn pci_name(list: &str, dev: &Path, kind: &str) -> Option<String> {
    let id = |name: &str| Some(read(dev.join(name))?.trim_start_matches("0x").to_string());
    Some(name_in_list(list, &id("vendor")?, &id("device")?, kind))
}

fn name_in_list(list: &str, vendor: &str, device: &str, kind: &str) -> String {
    let mut lines = list.lines().skip_while(|line| !line.starts_with(vendor));
    let vendor_name = match vendor {
        "1002" => "AMD",
        "8086" => "Intel",
        "10de" => "NVIDIA",
        "10ec" => "Realtek",
        "14c3" => "MediaTek",
        _      => lines.clone().next().and_then(|l| l.split_once("  ")).map_or("Unknown", |(_, name)| name),
    };
    lines.next();
    let name = lines
        .take_while(|line| line.starts_with('\t') || line.starts_with('#'))
        .find_map(|line| line.strip_prefix('\t')?.strip_prefix(device)?.strip_prefix("  "));
    match name {
        // `Vega 10 XL/XT [Radeon RX Vega 56/64]`: the sold name is in the brackets
        Some(name) => {
            let sold = name.rsplit_once('[').map_or(name, |(_, s)| s.trim_end_matches(']'));
            format!("{vendor_name} {sold}")
        }
        None => format!("{vendor_name} {kind} ({vendor}:{device})"),
    }
}

/// Native resolution of every connected display.
fn displays() -> Vec<String> {
    entries("/sys/class/drm").iter()
        .filter(|port| read(port.join("status")).as_deref() == Some("connected"))
        .filter_map(|port| read(port.join("modes"))?.lines().next().map(str::to_string))
        .collect()
}

fn parse_meminfo(text: &str) -> HashMap<String, u64> {
    text.lines()
        .filter_map(|line| line.split_once(':'))
        .filter_map(|(key, value)| Some((key.to_string(), value.split_whitespace().next()?.parse().ok()?)))
        .collect()
}

fn usage(meminfo: &HashMap<String, u64>, total: &str, free: &str) -> Option<Usage> {
    let total = *meminfo.get(total).filter(|kib| **kib > 0)?;
    let used  = total.saturating_sub(*meminfo.get(free)?);
    Some(Usage { used_mib: used / 1024, total_mib: total / 1024 })
}

fn battery() -> Option<Battery> {
    entries("/sys/class/power_supply").iter()
        .filter(|dev| read(dev.join("type")).as_deref() == Some("Battery"))
        // Mice and headsets have one too
        .filter(|dev| read(dev.join("scope")).as_deref() != Some("Device"))
        .find_map(|dev| Some(Battery {
            percent: read(dev.join("capacity"))?.parse().ok()?,
            status:  read(dev.join("status")).unwrap_or_default().to_lowercase(),
        }))
}

// ── Desktop ───────────────────────────────────────────────────────────────────

/// `ubuntu:GNOME` → `GNOME`. The distribution is known already.
fn desktop_name(value: &str) -> Option<String> {
    value.split(':')
        .find(|part| !part.is_empty() && !["ubuntu", "pop", "zorin"].contains(&part.to_ascii_lowercase().as_str()))
        .map(|part| if part == "KDE" { "KDE Plasma".to_string() } else { part.to_string() })
}

fn session() -> Option<String> {
    env("XDG_SESSION_TYPE").or_else(|| {
        let set = |name| env(name).is_some();
        if set("WAYLAND_DISPLAY") { Some("wayland".into()) } else if set("DISPLAY") { Some("x11".into()) } else { None }
    })
}

/// Name of a process. NixOS wraps programs as `.name-wrapped`.
fn process_name(dir: &Path) -> Option<String> {
    let name = read(dir.join("comm"))?;
    Some(match name.strip_prefix('.') {
        Some(rest) => rest.split("-wrap").next().unwrap_or(rest).to_string(),
        None       => name,
    })
}

fn find_window_manager() -> Option<String> {
    entries("/proc").iter()
        .filter(|dir| dir.file_name().is_some_and(|n| n.to_string_lossy().starts_with(|c: char| c.is_ascii_digit())))
        .filter_map(|dir| process_name(dir))
        .find_map(|name| WINDOW_MANAGERS.iter().find(|(process, _)| *process == name))
        .map(|(_, shown)| shown.to_string())
}

/// The terminal is one of the processes above this one.
fn find_terminal() -> Option<String> {
    let mut pid = std::process::id();
    for _ in 0..32 {
        let stat = read(format!("/proc/{pid}/stat"))?;
        pid = parent_pid(&stat)?;
        if pid <= 1 { break; }
        let Some(name) = process_name(Path::new(&format!("/proc/{pid}"))) else { break };
        if let Some(shown) = terminal_name(&name) {
            return Some(shown.to_string());
        }
    }
    env("TERM_PROGRAM").map(|name| terminal_name(&name).map_or(name.clone(), str::to_string))
}

fn terminal_name(process: &str) -> Option<&'static str> {
    // Short names must match fully: `st` is not `startx`
    TERMINALS.iter()
        .find(|(name, _)| process == *name || (name.len() > 4 && process.starts_with(name)) || process.strip_prefix(name).is_some_and(|r| r.starts_with([':', '-'])))
        .map(|(_, shown)| *shown)
}

/// The fourth field, counted after the process name, which may contain spaces and brackets.
fn parent_pid(stat: &str) -> Option<u32> {
    stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()
}

/// Theme, icons and font from the GTK settings, or from GNOME where there is no such file.
fn gtk_settings() -> HashMap<String, String> {
    let config = env("XDG_CONFIG_HOME").map(PathBuf::from)
        .or_else(|| env("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_default();
    let mut settings = read(config.join("gtk-3.0/settings.ini")).map(|t| parse_settings(&t)).unwrap_or_default();
    if env("XDG_CURRENT_DESKTOP").is_some() {
        for (key, gnome) in [("gtk-theme-name", "gtk-theme"), ("gtk-icon-theme-name", "icon-theme"), ("gtk-font-name", "font-name")] {
            if !settings.contains_key(key) {
                if let Some(value) = run("gsettings", &["get", "org.gnome.desktop.interface", gnome]) {
                    settings.insert(key.to_string(), value.trim_matches('\'').to_string());
                }
            }
        }
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_release() {
        let map = parse_settings("# comment=no\nPRETTY_NAME=\"Linux Mint 22\"\nID=linuxmint\nID_LIKE='ubuntu debian'\nEMPTY=\n");
        assert_eq!(map["PRETTY_NAME"], "Linux Mint 22");
        assert_eq!(map["ID_LIKE"], "ubuntu debian");
        assert_eq!(map.len(), 3);
    }

    #[test]
    fn processor() {
        let info = parse_cpuinfo("processor\t: 0\nmodel name\t: AMD EPYC 7B13\n\nprocessor\t: 1\nmodel name\t: AMD EPYC 7B13\n", None).unwrap();
        assert_eq!((info.model.as_str(), info.threads), ("AMD EPYC 7B13", 2));
        assert!(parse_cpuinfo("", None).is_none());
    }

    #[test]
    fn memory_use() {
        let map = parse_meminfo("MemTotal:       4194304 kB\nMemFree: 10 kB\nMemAvailable:   1048576 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n");
        assert_eq!(usage(&map, "MemTotal", "MemAvailable"), Some(Usage { used_mib: 3072, total_mib: 4096 }));
        assert_eq!(usage(&map, "SwapTotal", "SwapFree"), None);
    }

    #[test]
    fn graphics() {
        let list = "# list\n1002  Advanced Micro Devices, Inc. [AMD/ATI]\n\t687f  Vega 10 XL/XT [Radeon RX Vega 56/64]\n\t\t1002 0b36  Other\n1af4  Red Hat, Inc.\n\t1050  Virtio 1.0 GPU\n";
        assert_eq!(name_in_list(list, "1002", "687f", "graphics"), "AMD Radeon RX Vega 56/64");
        assert_eq!(name_in_list(list, "1af4", "1050", "graphics"), "Red Hat, Inc. Virtio 1.0 GPU");
        // A chip of the next vendor does not count
        assert_eq!(name_in_list(list, "1002", "1050", "graphics"), "AMD graphics (1002:1050)");
        assert_eq!(name_in_list("", "8086", "9a49", "graphics"), "Intel graphics (8086:9a49)");
    }

    #[test]
    fn processes() {
        assert_eq!(parent_pid("42 (tmux: server (x)) S 7 42 42 0"), Some(7));
        assert_eq!(terminal_name("gnome-terminal-"), Some("GNOME Terminal"));
        assert_eq!(terminal_name("tmux: server"), Some("tmux"));
        assert_eq!(terminal_name("startx"), None);
        assert_eq!(terminal_name("claude"), None);
    }

    #[test]
    fn names() {
        assert_eq!(desktop_name("ubuntu:GNOME").as_deref(), Some("GNOME"));
        assert_eq!(desktop_name("KDE").as_deref(), Some("KDE Plasma"));
        assert_eq!(with_vendor(Some("ASUSTeK COMPUTER INC.".into()), "ROG STRIX".into()), "ASUSTeK ROG STRIX");
        assert_eq!(with_vendor(Some("Dell Inc.".into()), "Dell XPS 13".into()), "Dell XPS 13");
    }
}
