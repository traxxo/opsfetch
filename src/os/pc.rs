//! The parts of this computer. Serial numbers and hardware addresses are left out on purpose.

use super::{linux, macos, read, run, Usage};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

const MIB: u64 = 1024 * 1024;

/// Block devices that are no drives.
const NO_DRIVES: &[&str] = &["loop", "zram", "ram", "dm-", "md", "sr", "nbd", "fd"];

#[derive(Debug, Default, Serialize)]
pub struct PcInfo {
    pub machine:   Option<String>,
    pub bios:      Option<String>,
    pub processor: Option<Processor>,
    pub graphics:  Vec<Graphics>,
    pub memory:    Option<Usage>,
    pub modules:   Vec<MemoryModule>,
    /// Slots for memory, used or not
    pub slots:     Option<usize>,
    pub drives:    Vec<Drive>,
    pub displays:  Vec<Display>,
    pub network:   Vec<NetworkCard>,
}

#[derive(Debug, Default, Serialize)]
pub struct Processor {
    pub model:       String,
    pub cores:       Option<usize>,
    pub threads:     usize,
    pub min_mhz:     Option<u64>,
    pub max_mhz:     Option<u64>,
    pub l3_cache_kib: Option<u64>,
    pub temperature: Option<i64>,
}

#[derive(Debug, Default, Serialize)]
pub struct Graphics {
    pub name:        String,
    pub driver:      Option<String>,
    pub memory:      Option<Usage>,
    pub temperature: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MemoryModule {
    pub size_mib: u64,
    pub kind:     Option<String>,
    /// Megatransfers per second at which it runs now
    pub speed:    Option<u64>,
    pub part:     Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Drive {
    pub device: String,
    pub model:  Option<String>,
    pub kind:   &'static str,
    pub bytes:  u64,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Display {
    pub port:       Option<String>,
    pub name:       Option<String>,
    pub resolution: Option<String>,
    pub inches:     Option<f64>,
    /// The highest refresh rate of the display, not the current one
    pub max_hz:     Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct NetworkCard {
    pub interface: String,
    pub name:      Option<String>,
    pub wireless:  bool,
    pub connected: bool,
    pub mbit:      Option<u64>,
}

pub fn collect() -> PcInfo {
    if cfg!(target_os = "macos") {
        return macos::collect_pc();
    }
    let pci = linux::pci_list();
    let (modules, slots) = read("/run/udev/data/+dmi:id").map(|text| parse_modules(&text)).unwrap_or_default();
    PcInfo {
        machine:   linux::machine(),
        bios:      bios(),
        processor: processor(),
        graphics:  graphics(&pci),
        memory:    linux::memory(),
        drives:    drives(),
        displays:  displays(),
        network:   network(&pci),
        modules,
        slots,
    }
}

fn number(path: impl AsRef<Path>) -> Option<u64> {
    read(path)?.parse().ok()
}

/// `American Megatrends 0602 (2018-08-16)`
fn bios() -> Option<String> {
    let dmi     = |name: &str| read(format!("/sys/devices/virtual/dmi/id/{name}"));
    let version = dmi("bios_version")?;
    let vendor  = dmi("bios_vendor").map(|v| format!("{} ", v.trim_end_matches([',', '.']).trim_end_matches(" Inc").trim_end_matches(',')));
    let date    = dmi("bios_date").and_then(|d| iso_date(&d)).map(|d| format!(" ({d})"));
    Some(format!("{}{version}{}", vendor.unwrap_or_default(), date.unwrap_or_default()))
}

/// `08/16/2018` → `2018-08-16`
fn iso_date(date: &str) -> Option<String> {
    match date.split('/').collect::<Vec<_>>()[..] {
        [month, day, year] => Some(format!("{year}-{month}-{day}")),
        _ => None,
    }
}

// ── Processor ─────────────────────────────────────────────────────────────────

fn processor() -> Option<Processor> {
    let cpu = linux::cpu()?;
    // Threads of one core name the same siblings, and cores that share a cache do as well
    let mut cores  = BTreeSet::new();
    let mut caches = HashMap::new();
    for dir in linux::entries("/sys/devices/system/cpu") {
        cores.extend(read(dir.join("topology/thread_siblings_list")).map(|siblings| {
            (read(dir.join("topology/physical_package_id")), siblings)
        }));
        let cache = dir.join("cache/index3");
        if let (Some(shared), Some(size)) = (read(cache.join("shared_cpu_list")), read(cache.join("size"))) {
            caches.insert(shared, size.trim_end_matches('K').parse::<u64>().unwrap_or(0));
        }
    }
    let min_khz = linux::entries("/sys/devices/system/cpu/cpufreq").iter()
        .filter_map(|policy| number(policy.join("cpuinfo_min_freq"))).min();
    let sensors = ["k10temp", "zenpower", "coretemp", "cpu_thermal"];
    Some(Processor {
        model:        cpu.model,
        threads:      cpu.threads,
        max_mhz:      cpu.max_mhz,
        min_mhz:      min_khz.map(|khz| khz / 1000),
        cores:        Some(cores.len()).filter(|n| *n > 0),
        l3_cache_kib: Some(caches.values().sum()).filter(|kib| *kib > 0),
        temperature:  linux::entries("/sys/class/hwmon").iter()
            .find(|dir| read(dir.join("name")).is_some_and(|name| sensors.contains(&name.as_str())))
            .and_then(|dir| temperature(dir)),
    })
}

/// Degrees Celsius of the first sensor of a chip.
fn temperature(hwmon: &Path) -> Option<i64> {
    read(hwmon.join("temp1_input"))?.parse::<i64>().ok().map(|milli| milli / 1000)
}

// ── Graphics ──────────────────────────────────────────────────────────────────

fn graphics(pci: &str) -> Vec<Graphics> {
    linux::gpus(pci).into_iter().map(|(dir, name)| {
        let driver = std::fs::read_link(dir.join("driver")).ok()
            .and_then(|link| Some(link.file_name()?.to_string_lossy().into_owned()));
        let address = dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // The driver of NVIDIA tells its values only to its own program
        let nvidia = if driver.as_deref() == Some("nvidia") {
            run("nvidia-smi", &["--query-gpu=pci.bus_id,memory.used,memory.total,temperature.gpu", "--format=csv,noheader,nounits"])
                .and_then(|text| parse_nvidia(&text, &address))
        } else {
            None
        };
        let (memory, temperature) = nvidia.unwrap_or_else(|| {
            let memory = number(dir.join("mem_info_vram_used")).zip(number(dir.join("mem_info_vram_total")))
                .map(|(used, total)| Usage { used_mib: used / MIB, total_mib: total / MIB });
            let hwmon = linux::entries(&dir.join("hwmon").to_string_lossy());
            (memory, hwmon.first().and_then(|dir| temperature(dir)))
        });
        Graphics { name, driver, memory, temperature }
    }).collect()
}

/// `00000000:01:00.0, 812, 10240, 43`. The address is longer than in /sys.
fn parse_nvidia(text: &str, address: &str) -> Option<(Option<Usage>, Option<i64>)> {
    let fields: Vec<&str> = text.lines()
        .find(|line| line.split(',').next().is_some_and(|a| a.trim().to_lowercase().ends_with(&address.to_lowercase())))?
        .split(',').map(str::trim).collect();
    let usage = fields.get(1)?.parse().ok().zip(fields.get(2)?.parse().ok())
        .map(|(used_mib, total_mib)| Usage { used_mib, total_mib });
    Some((usage, fields.get(3)?.parse().ok()))
}

// ── Memory ────────────────────────────────────────────────────────────────────

/// Memory modules as udev has read them at boot. The source itself is only for root.
fn parse_modules(text: &str) -> (Vec<MemoryModule>, Option<usize>) {
    let values: HashMap<&str, &str> = text.lines()
        .filter_map(|line| line.strip_prefix("E:MEMORY_")?.split_once('='))
        .collect();
    let slots = values.get("ARRAY_NUM_DEVICES").and_then(|n| n.parse::<usize>().ok());
    let modules = (0..slots.unwrap_or(0).min(256)).filter_map(|i| {
        let get    = |key: &str| values.get(format!("DEVICE_{i}_{key}").as_str()).copied();
        let known  = |key: &str| get(key).map(str::trim).filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("unknown"));
        let number = |key: &str| get(key).and_then(|n| n.parse::<u64>().ok()).filter(|n| *n > 0);
        let speed  = match (number("CONFIGURED_SPEED_MTS"), number("SPEED_MTS")) {
            // Some boards give the clock here, which is half the transfers
            (Some(now), Some(rated)) if (now * 2).abs_diff(rated) <= 2 => Some(rated),
            (now, rated) => now.or(rated),
        };
        Some(MemoryModule {
            size_mib: number("SIZE")? / MIB,
            kind:     known("TYPE").map(str::to_string),
            part:     known("PART_NUMBER").map(str::to_string),
            speed,
        })
    }).collect();
    (modules, slots)
}

// ── Drives, displays and network ──────────────────────────────────────────────

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

fn drives() -> Vec<Drive> {
    linux::entries("/sys/block").iter().filter_map(|dir| {
        let device = file_name(dir);
        if NO_DRIVES.iter().any(|start| device.starts_with(start)) {
            return None;
        }
        // Always in blocks of 512 bytes. A card reader without a card has none.
        let bytes = number(dir.join("size")).filter(|n| *n > 0)? * 512;
        let usb   = dir.canonicalize().is_ok_and(|path| path.to_string_lossy().contains("/usb"));
        let kind  = match device.as_str() {
            _ if usb                       => "USB",
            d if d.starts_with("nvme")     => "NVMe",
            d if d.starts_with("mmcblk")   => "Flash",
            d if d.starts_with("vd") || d.starts_with("xvd") => "virtual",
            _ if number(dir.join("queue/rotational")) == Some(1) => "HDD",
            _                              => "SSD",
        };
        let model = read(dir.join("device/model")).or_else(|| read(dir.join("device/name")));
        Some(Drive { device, model, kind, bytes })
    }).collect()
}

fn displays() -> Vec<Display> {
    linux::entries("/sys/class/drm").iter()
        .filter(|port| read(port.join("status")).as_deref() == Some("connected"))
        .map(|port| Display {
            // `card1-DP-2` → `DP-2`
            port:       file_name(port).split_once('-').map(|(_, name)| name.to_string()),
            resolution: read(port.join("modes")).and_then(|m| m.lines().next().map(str::to_string)),
            ..std::fs::read(port.join("edid")).ok().and_then(|edid| parse_edid(&edid)).unwrap_or_default()
        })
        .collect()
}

/// Name, size and refresh rate from the data sheet that a display sends.
fn parse_edid(edid: &[u8]) -> Option<Display> {
    if edid.len() < 128 || edid[..8] != [0, 255, 255, 255, 255, 255, 255, 0] {
        return None;
    }
    let mut display = Display::default();
    // In millimetres with the first timing, or else in centimetres
    let timing = &edid[54..72];
    let (mut w, mut h) = (0, 0);
    if timing[0] != 0 || timing[1] != 0 {
        w = u32::from(timing[12]) | u32::from(timing[14] >> 4) << 8;
        h = u32::from(timing[13]) | u32::from(timing[14] & 15) << 8;
    }
    if w == 0 || h == 0 {
        (w, h) = (u32::from(edid[21]) * 10, u32::from(edid[22]) * 10);
    }
    if w > 0 && h > 0 {
        let inches = f64::from(w * w + h * h).sqrt() / 25.4;
        display.inches = Some((inches * 10.0).round() / 10.0);
    }
    for block in edid[54..126].chunks(18).filter(|b| b[..3] == [0, 0, 0]) {
        match block[3] {
            0xFC => {
                let name = String::from_utf8_lossy(&block[5..]);
                let name: String = name.chars().take_while(|c| *c != '\n').filter(|c| !c.is_control()).collect();
                display.name = Some(name.trim().to_string()).filter(|n| !n.is_empty());
            }
            0xFD => display.max_hz = Some(u32::from(block[6]) + if block[4] & 2 != 0 { 255 } else { 0 }),
            _ => {}
        }
    }
    Some(display)
}

fn network(pci: &str) -> Vec<NetworkCard> {
    linux::entries("/sys/class/net").iter()
        // Bridges and tunnels have no device
        .filter(|dir| dir.join("device").exists())
        .map(|dir| {
            let connected = read(dir.join("operstate")).as_deref() == Some("up");
            NetworkCard {
                interface: file_name(dir),
                name:      linux::pci_name(pci, &dir.join("device"), "network card")
                    .filter(|_| dir.join("device/class").exists())
                    // USB: the name is one level higher
                    .or_else(|| read(dir.join("device").canonicalize().ok()?.parent()?.join("product"))),
                wireless:  dir.join("wireless").exists() || dir.join("phy80211").exists(),
                mbit:      number(dir.join("speed")).filter(|n| connected && *n > 0),
                connected,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_modules() {
        let text = "E:MEMORY_ARRAY_NUM_DEVICES=3\n\
                    E:MEMORY_DEVICE_0_SIZE=8589934592\nE:MEMORY_DEVICE_0_TYPE=DDR4\nE:MEMORY_DEVICE_0_SPEED_MTS=1866\n\
                    E:MEMORY_DEVICE_0_CONFIGURED_SPEED_MTS=933\nE:MEMORY_DEVICE_0_PART_NUMBER=F4-3200C16\n\
                    E:MEMORY_DEVICE_1_TYPE=Unknown\n\
                    E:MEMORY_DEVICE_2_SIZE=17179869184\nE:MEMORY_DEVICE_2_TYPE=Unknown\nE:MEMORY_DEVICE_2_SPEED_MTS=6000\n\
                    E:MEMORY_DEVICE_2_CONFIGURED_SPEED_MTS=4800\n";
        let (modules, slots) = parse_modules(text);
        assert_eq!(slots, Some(3));
        assert_eq!(modules, [
            MemoryModule { size_mib: 8192, kind: Some("DDR4".into()), speed: Some(1866), part: Some("F4-3200C16".into()) },
            MemoryModule { size_mib: 16384, kind: None, speed: Some(4800), part: None },
        ]);
        assert_eq!(parse_modules(""), (vec![], None));
    }

    #[test]
    fn display_data() {
        let mut edid = [0u8; 128];
        edid[..8].copy_from_slice(&[0, 255, 255, 255, 255, 255, 255, 0]);
        edid[54] = 1;
        // 797 x 334 mm
        edid[66..69].copy_from_slice(&[0x1d, 0x4e, 0x31]);
        edid[72..90].copy_from_slice(b"\0\0\0\xFD\0\x30\xA5\xFA\xFA\x5A\x01\n      ");
        edid[90..108].copy_from_slice(b"\0\0\0\xFC\0VG34VQL3A\n   ");
        // The serial number is not read
        edid[108..126].copy_from_slice(b"\0\0\0\xFF\0SECRET\n      ");
        assert_eq!(parse_edid(&edid), Some(Display {
            name: Some("VG34VQL3A".into()), inches: Some(34.0), max_hz: Some(165), ..Display::default()
        }));
        assert_eq!(parse_edid(&[]), None);
        assert_eq!(parse_edid(&[7; 128]), None);
    }

    #[test]
    fn nvidia() {
        let text = "00000000:01:00.0, 812, 10240, 43\n00000000:02:00.0, [N/A], [N/A], 50";
        assert_eq!(parse_nvidia(text, "0000:01:00.0"), Some((Some(Usage { used_mib: 812, total_mib: 10240 }), Some(43))));
        assert_eq!(parse_nvidia(text, "0000:02:00.0"), Some((None, Some(50))));
        assert_eq!(parse_nvidia(text, "0000:03:00.0"), None);
    }

    #[test]
    fn dates() {
        assert_eq!(iso_date("08/16/2018").as_deref(), Some("2018-08-16"));
        assert_eq!(iso_date("unknown"), None);
    }
}
