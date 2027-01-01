//! macOS: asks the small programs that come with the system.

use super::pc::{Display, Graphics, PcInfo, Processor};
use super::{clean_cpu, disk, env, run, Battery, CpuInfo, OsInfo, Usage};
use std::time::{SystemTime, UNIX_EPOCH};

const MIB: u64 = 1024 * 1024;

pub fn collect() -> OsInfo {
    let (gpus, displays) = parse_displays(&run("system_profiler", &["SPDisplaysDataType"]).unwrap_or_default());
    OsInfo {
        host:        run("hostname", &["-s"]),
        name:        format!("macOS {}", run("sw_vers", &["-productVersion"]).unwrap_or_default()).trim_end().to_string(),
        ids:         vec!["macos".to_string()],
        kernel:      sysctl("kern.osrelease").map(|v| format!("Darwin {v}")),
        machine:     sysctl("hw.model"),
        uptime_secs: sysctl("kern.boottime").and_then(|text| uptime(&text)),
        terminal:    env("TERM_PROGRAM").map(|t| t.trim_end_matches(".app").replace('_', " ")),
        desktop:     Some("Aqua".to_string()),
        cpu:         cpu(),
        memory:      memory(),
        swap:        sysctl("vm.swapusage").and_then(|text| parse_swap(&text)),
        // `/` is only the sealed system volume
        disk:        disk("/System/Volumes/Data").or_else(|| disk("/")),
        battery:     run("pmset", &["-g", "batt"]).and_then(|text| parse_battery(&text)),
        gpus,
        displays,
        ..OsInfo::default()
    }
}

/// Less than on Linux, as the details would need slow reports.
pub fn collect_pc() -> PcInfo {
    let (gpus, displays) = parse_displays(&run("system_profiler", &["SPDisplaysDataType"]).unwrap_or_default());
    PcInfo {
        machine:   sysctl("hw.model"),
        processor: cpu().map(|cpu| Processor {
            model:   cpu.model,
            threads: cpu.threads,
            max_mhz: cpu.max_mhz,
            cores:   sysctl("hw.physicalcpu").and_then(|n| n.parse().ok()),
            ..Processor::default()
        }),
        graphics:  gpus.into_iter().map(|name| Graphics { name, ..Graphics::default() }).collect(),
        memory:    memory(),
        displays:  displays.into_iter().map(|r| Display { resolution: Some(r), ..Display::default() }).collect(),
        ..PcInfo::default()
    }
}

fn sysctl(name: &str) -> Option<String> {
    run("sysctl", &["-n", name])
}

/// `{ sec = 1767225600, usec = 0 } Thu Jan  1 ...`
fn uptime(boottime: &str) -> Option<u64> {
    let booted: u64 = boottime.split("sec = ").nth(1)?.split(',').next()?.trim().parse().ok()?;
    SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs().checked_sub(booted)
}

fn cpu() -> Option<CpuInfo> {
    Some(CpuInfo {
        model:   clean_cpu(&sysctl("machdep.cpu.brand_string")?),
        threads: sysctl("hw.ncpu")?.parse().ok()?,
        max_mhz: sysctl("hw.cpufrequency_max").and_then(|hz| hz.parse::<u64>().ok()).map(|hz| hz / 1_000_000),
    })
}

fn memory() -> Option<Usage> {
    let total = sysctl("hw.memsize")?.parse::<u64>().ok()?;
    Some(Usage { used_mib: parse_vm_stat(&run("vm_stat", &[])?)? / MIB, total_mib: total / MIB })
}

/// Bytes in use, counted like the Activity Monitor: active, wired and compressed.
fn parse_vm_stat(text: &str) -> Option<u64> {
    let page: u64 = text.split("page size of ").nth(1)?.split(' ').next()?.parse().ok()?;
    let pages = |label: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(label))
            .and_then(|n| n.trim().trim_end_matches('.').parse::<u64>().ok())
    };
    Some(page * (pages("Pages active:")? + pages("Pages wired down:")? + pages("Pages occupied by compressor:")?))
}

/// `total = 2048.00M  used = 1024.50M  free = ...`
fn parse_swap(text: &str) -> Option<Usage> {
    let value = |label: &str| -> Option<u64> {
        let number = text.split(label).nth(1)?.split('M').next()?;
        // Some languages write the fraction with a comma
        number.trim().replace(',', ".").parse::<f64>().ok().map(|v| v as u64)
    };
    Some(Usage { used_mib: value("used = ")?, total_mib: value("total = ")? }).filter(|s| s.total_mib > 0)
}

/// `-InternalBattery-0 (id=123) 85%; discharging; 4:10 remaining present: true`
fn parse_battery(text: &str) -> Option<Battery> {
    let line = text.lines().find(|l| l.contains("InternalBattery"))?;
    let mut parts = line.split(';');
    let percent = parts.next()?.split_whitespace().last()?.trim_end_matches('%').parse().ok()?;
    Some(Battery { percent, status: parts.next().unwrap_or_default().trim().to_string() })
}

/// Names of the graphics chips and resolutions of the displays.
fn parse_displays(text: &str) -> (Vec<String>, Vec<String>) {
    let values = |label: &str| -> Vec<String> {
        text.lines().filter_map(|l| l.trim().strip_prefix(label)).map(|v| v.trim().to_string()).collect()
    };
    let displays = values("Resolution:").iter()
        .map(|r| r.split_whitespace().take(3).collect::<String>())
        .collect();
    (values("Chipset Model:"), displays)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_in_use() {
        let text = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\n\
                    Pages free:                  1000.\nPages active:                 100.\n\
                    Pages wired down:              20.\nPages occupied by compressor:   8.\n";
        assert_eq!(parse_vm_stat(text), Some(128 * 16384));
    }

    #[test]
    fn swap() {
        let usage = |used_mib, total_mib| Some(Usage { used_mib, total_mib });
        assert_eq!(parse_swap("total = 2048.00M  used = 1024.50M  free = 1023.50M  (encrypted)"), usage(1024, 2048));
        assert_eq!(parse_swap("total = 2048,00M  used = 1024,50M  free = 1023,50M"), usage(1024, 2048));
        assert_eq!(parse_swap("total = 0.00M  used = 0.00M  free = 0.00M"), None);
    }

    #[test]
    fn battery() {
        let text = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1234)\t85%; discharging; 4:10 remaining present: true";
        assert_eq!(parse_battery(text), Some(Battery { percent: 85, status: "discharging".into() }));
        assert_eq!(parse_battery("Now drawing from 'AC Power'"), None);
    }

    #[test]
    fn graphics() {
        let text = "Graphics/Displays:\n    Apple M2:\n      Chipset Model: Apple M2\n      Displays:\n        Color LCD:\n          Resolution: 2560 x 1664 Retina\n";
        assert_eq!(parse_displays(text), (vec!["Apple M2".to_string()], vec!["2560x1664".to_string()]));
    }
}
