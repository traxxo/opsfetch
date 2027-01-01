use crate::{
    art::{self, Logo},
    display::{dim_line, format_memory, hdr, RenderOpts},
    frame::{add_sections, paint, Rgb},
    os::{OsInfo, Usage},
    scanner::FocusedResult,
};

/// Length of a usage bar
const BAR_W: usize = 12;

const GREEN:  Rgb = ( 80, 200, 120);
const YELLOW: Rgb = (240, 190,  70);
const RED:    Rgb = (240,  90,  90);

/// The logo of the distribution, or of the first one it is based on.
pub fn logo(result: &FocusedResult) -> &'static Logo {
    let FocusedResult::Os(info) = result else { return &art::LOGO_LINUX };
    info.ids.iter().find_map(|id| distro_logo(id)).unwrap_or(&art::LOGO_LINUX)
}

fn distro_logo(id: &str) -> Option<&'static Logo> {
    Some(match id {
        "arch" | "archarm"                       => &art::LOGO_ARCH,
        "debian" | "raspbian"                    => &art::LOGO_DEBIAN,
        "ubuntu"                                 => &art::LOGO_UBUNTU,
        "fedora"                                 => &art::LOGO_FEDORA,
        "nixos"                                  => &art::LOGO_NIXOS,
        "alpine"                                 => &art::LOGO_ALPINE,
        "manjaro" | "manjaro-arm"                => &art::LOGO_MANJARO,
        "macos"                                  => &art::LOGO_MACOS,
        _                                        => return None,
    })
}

pub(crate) fn build_os_info(info: &OsInfo, logo: &Logo, opts: &RenderOpts) -> Vec<String> {
    let uc = opts.color;
    let c  = logo.main_color();

    // ── Title ─────────────────────────────────────────────────────────────
    let mut v: Vec<String> = Vec::new();
    let title: Vec<&str> = [&info.user, &info.host].into_iter().flatten().map(String::as_str).collect();
    if !title.is_empty() {
        v.push(hdr(&title.join("@"), uc, c));
    }
    let uptime = info.uptime_secs.map(|secs| format!(" · up {}", format_uptime(secs))).unwrap_or_default();
    v.push(dim_line(&format!("{} {}{uptime}", info.name, info.arch), uc));

    // ── Sections ──────────────────────────────────────────────────────────
    let packages: Vec<String> = info.packages.iter().map(|p| format!("{} ({})", p.count, p.manager)).collect();
    let cpu = info.cpu.as_ref().map(|cpu| {
        let speed = cpu.max_mhz.map(|mhz| format!(" @ {:.2} GHz", mhz as f64 / 1000.0)).unwrap_or_default();
        format!("{} ({}){speed}", cpu.model, cpu.threads)
    });
    let usage   = |usage: &Option<Usage>| usage.as_ref().map(|u| usage_bar(u, uc));
    let battery = info.battery.as_ref().map(|b| {
        // Here a low value is the bad one
        let color = level(100 - u64::from(b.percent.min(100)));
        format!("{} {:>3}%  {}", bar(u64::from(b.percent), color, uc), b.percent, b.status).trim_end().to_string()
    });
    let mut sections = vec![
        ("System", vec![
            ("Kernel",   info.kernel.clone()),
            ("Machine",  info.machine.clone()),
            ("Packages", list(&packages)),
            ("Shell",    info.shell.clone()),
            ("Terminal", info.terminal.clone()),
            ("Locale",   info.locale.clone()),
        ]),
        ("Hardware", vec![
            ("CPU",      cpu),
            ("GPU",      list(&info.gpus)),
            ("Display",  list(&info.displays)),
            ("Memory",   usage(&info.memory)),
            ("Swap",     usage(&info.swap)),
            ("Disk",     usage(&info.disk)),
            ("Battery",  battery),
        ]),
    ];
    // A server has none of these
    if info.desktop.is_some() || info.window_manager.is_some() {
        let session = info.session.as_ref().filter(|s| *s != "tty").map(|s| format!(" ({s})")).unwrap_or_default();
        sections.push(("Desktop", vec![
            ("Session",  info.desktop.as_ref().map(|d| format!("{d}{session}"))),
            ("Windows",  info.window_manager.clone()),
            ("Theme",    info.theme.clone()),
            ("Icons",    info.icons.clone()),
            ("Font",     info.font.clone()),
        ]));
    }

    add_sections(&mut v, sections, logo, opts);

    if uc {
        v.push(String::new());
        v.push(palette());
    }
    v
}

fn list(items: &[String]) -> Option<String> {
    (!items.is_empty()).then(|| items.join(", "))
}

/// The 16 colours of the terminal theme, the normal ones and then the bright ones.
fn palette() -> String {
    let dots: String = (30..38).chain(90..98).map(|code| format!("\x1b[{code}m● ")).collect();
    format!("  {}\x1b[0m", dots.trim_end())
}

/// Colour for how full something is.
fn level(percent: u64) -> Rgb {
    match percent {
        0..70  => GREEN,
        70..90 => YELLOW,
        _      => RED,
    }
}

fn bar(percent: u64, color: Rgb, uc: bool) -> String {
    let full = ((percent.min(100) as usize * BAR_W) + 50) / 100;
    format!("{}{}", paint(&"█".repeat(full), color, uc), dim_line(&"░".repeat(BAR_W - full), uc))
}

/// `████░░░░░░░░  37%  11.6 / 31.3 GiB`
pub(crate) fn usage_bar(usage: &Usage, uc: bool) -> String {
    let percent = (usage.used_mib * 100).checked_div(usage.total_mib).unwrap_or(0);
    let (used, total) = (format_memory(usage.used_mib), format_memory(usage.total_mib));
    // Name the unit once if it is the same
    let used = match (used.split_once(' '), total.split_once(' ')) {
        (Some((number, a)), Some((_, b))) if a == b => number,
        _ => &used,
    };
    format!("{} {percent:>3}%  {used} / {total}", bar(percent, level(percent), uc))
}

/// The two largest units: `1 day, 12 hours`
fn format_uptime(secs: u64) -> String {
    let units = [("day", secs / 86_400), ("hour", secs / 3600 % 24), ("minute", secs / 60 % 60)];
    let parts: Vec<String> = units.iter()
        .skip_while(|(_, n)| *n == 0)
        .take(2)
        .filter(|(_, n)| *n > 0)
        .map(|(unit, n)| format!("{n} {}", crate::display::plural(*n as usize, unit)))
        .collect();
    if parts.is_empty() { "less than a minute".to_string() } else { parts.join(", ") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::visible_len;

    #[test]
    fn uptime() {
        assert_eq!(format_uptime(30), "less than a minute");
        assert_eq!(format_uptime(3600), "1 hour");
        assert_eq!(format_uptime(86_400 + 2 * 3600 + 300), "1 day, 2 hours");
        assert_eq!(format_uptime(3 * 86_400 + 300), "3 days");
    }

    #[test]
    fn usage() {
        assert_eq!(usage_bar(&Usage { used_mib: 512, total_mib: 2048 }, false), "███░░░░░░░░░  25%  512 MiB / 2 GiB");
        assert_eq!(usage_bar(&Usage { used_mib: 1536, total_mib: 2048 }, false), "█████████░░░  75%  1.5 / 2 GiB");
        assert_eq!(bar(0, GREEN, false), "░".repeat(BAR_W));
        assert_eq!(bar(100, RED, false), "█".repeat(BAR_W));
        assert_eq!((level(69), level(70), level(90)), (GREEN, YELLOW, RED));
    }

    #[test]
    fn frames_are_straight_and_fit_next_to_the_logo() {
        let info = OsInfo {
            name:    "Arch Linux".into(),
            machine: Some("a very long name ".repeat(9)),
            memory:  Some(Usage { used_mib: 1, total_mib: 2 }),
            ..OsInfo::default()
        };
        for color in [false, true] {
            let opts   = RenderOpts { color, minimal: false, width: 90 };
            let lines  = build_os_info(&info, &art::LOGO_ARCH, &opts);
            let widths: Vec<usize> = lines.iter().filter(|l| l.contains(['│', '╭', '╰'])).map(|l| visible_len(l)).collect();
            assert_eq!(widths, [opts.text_width(&art::LOGO_ARCH); 6]);
        }
    }

    #[test]
    fn unknown_distributions_use_the_one_they_are_based_on() {
        let logo_of = |ids: &[&str]| {
            let ids = ids.iter().map(|id| id.to_string()).collect();
            logo(&FocusedResult::Os(Box::new(OsInfo { ids, ..OsInfo::default() })))
        };
        assert!(logo_of(&["linuxmint", "ubuntu", "debian"]).pixels == art::LOGO_UBUNTU.pixels);
        assert!(logo_of(&["something"]).pixels == art::LOGO_LINUX.pixels);
    }

    #[test]
    fn a_server_has_no_desktop_section() {
        let info  = OsInfo { name: "Debian".into(), session: Some("tty".into()), ..OsInfo::default() };
        let lines = build_os_info(&info, &art::LOGO_DEBIAN, &RenderOpts { color: false, minimal: true, width: 80 });
        assert!(lines[0].starts_with("Debian"));
        assert!(!lines.iter().any(|l| l == "Desktop" || l == "Hardware"));
    }
}
