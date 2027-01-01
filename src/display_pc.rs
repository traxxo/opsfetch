use crate::{
    art::Logo,
    display::{dim_line, format_memory, hdr, plural, RenderOpts},
    display_os::usage_bar,
    frame::{add_sections, Row},
    os::pc::{Display, Drive, Graphics, MemoryModule, NetworkCard, PcInfo, Processor},
};

pub(crate) fn build_pc_info(info: &PcInfo, logo: &Logo, opts: &RenderOpts) -> Vec<String> {
    let uc = opts.color;
    let mut v = vec![hdr(info.machine.as_deref().unwrap_or("This computer"), uc, logo.main_color())];
    if let Some(bios) = &info.bios {
        v.push(dim_line(&format!("BIOS {bios}"), uc));
    }

    let mut sections: Vec<(&str, Vec<Row>)> = Vec::new();
    if let Some(cpu) = &info.processor {
        sections.push(("Processor", processor(cpu)));
    }
    sections.extend(info.graphics.iter().map(|gpu| ("Graphics", graphics(gpu, uc))));
    sections.push(("Memory", vec![
        ("Usage",   info.memory.as_ref().map(|m| usage_bar(m, uc))),
        ("Modules", modules(&info.modules, info.slots)),
        ("Speed",   speed(&info.modules)),
        ("Part",    info.modules.first().and_then(|m| m.part.clone())
            .filter(|part| info.modules.iter().all(|m| m.part.as_ref() == Some(part)))),
    ]));
    sections.push(("Storage", info.drives.iter().map(|d| (d.device.as_str(), Some(drive(d)))).collect()));
    sections.push(("Display", info.displays.iter()
        .map(|d| (d.port.as_deref().unwrap_or("Screen"), display(d))).collect()));
    sections.push(("Network", info.network.iter().map(|n| (n.interface.as_str(), Some(network(n)))).collect()));
    add_sections(&mut v, sections, logo, opts);
    v
}

/// Join the parts that are known.
fn join(parts: impl IntoIterator<Item = Option<String>>) -> Option<String> {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

fn degrees(temperature: Option<i64>) -> Option<String> {
    temperature.map(|t| format!("{t} °C"))
}

fn processor(cpu: &Processor) -> Vec<Row<'static>> {
    let ghz   = |mhz: u64| format!("{:.2}", mhz as f64 / 1000.0);
    let clock = match (cpu.min_mhz, cpu.max_mhz) {
        (Some(min), Some(max)) if min < max => Some(format!("{} – {} GHz", ghz(min), ghz(max))),
        (_, max) => max.map(|max| format!("{} GHz", ghz(max))),
    };
    vec![
        ("Model", Some(cpu.model.clone())),
        ("Cores", join([
            cpu.cores.map(|n| format!("{n} {}", plural(n, "core"))),
            Some(format!("{} {}", cpu.threads, plural(cpu.threads, "thread"))),
        ])),
        ("Clock", clock),
        ("L3 Cache", cpu.l3_cache_kib.map(|kib| format_memory(kib / 1024))),
        ("Temp", degrees(cpu.temperature)),
    ]
}

fn graphics(gpu: &Graphics, uc: bool) -> Vec<Row<'static>> {
    vec![
        ("Model",  Some(gpu.name.clone())),
        ("VRAM",   gpu.memory.as_ref().map(|m| usage_bar(m, uc))),
        ("Driver", gpu.driver.clone()),
        ("Temp",   degrees(gpu.temperature)),
    ]
}

/// `4 × 8 GiB DDR4 · 4 of 4 slots`
fn modules(modules: &[MemoryModule], slots: Option<usize>) -> Option<String> {
    let mut groups: Vec<(String, usize)> = Vec::new();
    for module in modules {
        let name = format!("{} {}", format_memory(module.size_mib), module.kind.as_deref().unwrap_or_default());
        match groups.iter_mut().find(|(other, _)| *other == name) {
            Some((_, n)) => *n += 1,
            None         => groups.push((name, 1)),
        }
    }
    let list: Vec<String> = groups.iter().map(|(name, n)| format!("{n} × {}", name.trim_end())).collect();
    join([
        Some(list.join(" + ")).filter(|l| !l.is_empty()),
        slots.filter(|_| !modules.is_empty()).map(|slots| format!("{} of {slots} slots", modules.len())),
    ])
}

/// All modules run at the speed of the slowest one.
fn speed(modules: &[MemoryModule]) -> Option<String> {
    modules.iter().filter_map(|m| m.speed).min().map(|mts| format!("{mts} MT/s"))
}

fn drive(drive: &Drive) -> String {
    format!("{} {}{}", format_bytes(drive.bytes), drive.kind, drive.model.as_ref().map(|m| format!(" · {m}")).unwrap_or_default())
}

/// In steps of 1000, as drives are sold.
fn format_bytes(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    if gb >= 1000.0 {
        format!("{} TB", (gb / 100.0).round() / 10.0)
    } else {
        format!("{} GB", gb.round())
    }
}

fn display(display: &Display) -> Option<String> {
    join([
        display.name.clone(),
        display.inches.map(|i| format!("{i}″")),
        display.resolution.clone(),
        display.max_hz.map(|hz| format!("{hz} Hz")),
    ])
}

fn network(card: &NetworkCard) -> String {
    let state = match card.mbit {
        _ if !card.connected    => "not connected".to_string(),
        Some(n) if n >= 1000    => format!("{} Gbit/s", n as f64 / 1000.0),
        Some(n)                 => format!("{n} Mbit/s"),
        None if card.wireless   => "Wi-Fi".to_string(),
        None                    => "connected".to_string(),
    };
    format!("{state}{}", card.name.as_ref().map(|n| format!(" · {n}")).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory() {
        let module = |size_mib, speed| MemoryModule { size_mib, kind: Some("DDR5".into()), speed: Some(speed), part: None };
        let mixed  = [module(8192, 5600), module(8192, 5600), module(16384, 4800)];
        assert_eq!(modules(&mixed, Some(4)).as_deref(), Some("2 × 8 GiB DDR5 + 1 × 16 GiB DDR5 · 3 of 4 slots"));
        assert_eq!(speed(&mixed).as_deref(), Some("4800 MT/s"));
        assert_eq!(modules(&[], Some(4)), None);
    }

    #[test]
    fn sizes_and_speeds() {
        assert_eq!(format_bytes(488_397_168 * 512), "250 GB");
        assert_eq!(format_bytes(3_907_029_168 * 512), "2 TB");
        let card = |connected, mbit| NetworkCard { interface: "eth0".into(), name: None, wireless: false, connected, mbit };
        assert_eq!(network(&card(true, Some(2500))), "2.5 Gbit/s");
        assert_eq!(network(&card(true, Some(100))), "100 Mbit/s");
        assert_eq!(network(&card(false, None)), "not connected");
    }

    #[test]
    fn nothing_known() {
        let lines = build_pc_info(&PcInfo::default(), &crate::art::LOGO_PC, &RenderOpts { color: false, minimal: true, width: 80 });
        assert_eq!(lines, ["This computer"]);
    }
}
