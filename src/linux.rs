use super::*;
use std::{
    fs,
    path::{Path, PathBuf},
};
fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path)
        .unwrap_or_default()
        .trim_matches(|c: char| c.is_whitespace() || c == '\0')
        .into()
}
fn entries(dir: &str) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}
fn value<'a>(s: &'a str, key: &str) -> &'a str {
    s.lines()
        .find_map(|l| l.strip_prefix(key))
        .unwrap_or("")
        .trim()
        .trim_matches('"')
}
fn number(s: &str) -> u64 {
    s.split(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap_or("")
        .parse()
        .unwrap_or(0)
}
fn packages(f: &mut Facts) {
    let count_records = |path, prefix: &[u8]| {
        fs::read(path).map_or(0, |data| {
            data.split(|&b| b == b'\n')
                .filter(|line| line.starts_with(prefix))
                .count()
        })
    };
    f.count(
        "dpkg",
        count_records("/var/lib/dpkg/status", b"Status: install ok installed"),
    );
    f.directory("pacman", "/var/lib/pacman/local", |s| {
        s != "ALPM_DB_VERSION"
    });
    f.count("apk", count_records("/lib/apk/db/installed", b"P:"));
    f.directory("xbps", "/var/db/xbps", |s| s.ends_with("-files.plist"));
    f.directory("flatpak", "/var/lib/flatpak/app", |s| !s.starts_with('.'));
    f.directory("snap", "/snap", |s| !matches!(s, "bin" | "README"));
}
fn gpu(ids: &str, v: &str, d: &str) -> String {
    let maker = match v {
        "10de" => "NVIDIA",
        "1002" => "AMD",
        "8086" => "Intel",
        _ => "",
    };
    let vendor = format!("{v}  ");
    let device = format!("\t{d}  ");
    if let Some(name) = ids
        .lines()
        .skip_while(|l| !l.starts_with(&vendor))
        .skip(1)
        .take_while(|l| l.starts_with(['\t', '#']))
        .find_map(|l| l.strip_prefix(&device))
    {
        let short = name.rsplit('[').next().unwrap().trim_end_matches(']');
        format!("{maker} {short}").trim().into()
    } else if maker.is_empty() {
        String::new()
    } else {
        format!("{maker} GPU")
    }
}
fn gpus() -> Vec<String> {
    let mut out = vec![];
    let mut ids = None;
    for p in entries("/sys/bus/pci/devices") {
        if !read(p.join("class")).starts_with("0x03") {
            continue;
        }
        let db = ids.get_or_insert_with(|| {
            fs::read_to_string("/usr/share/misc/pci.ids")
                .or_else(|_| fs::read_to_string("/usr/share/hwdata/pci.ids"))
                .unwrap_or_default()
        });
        let name = gpu(
            db,
            read(p.join("vendor")).trim_start_matches("0x"),
            read(p.join("device")).trim_start_matches("0x"),
        );
        if !name.is_empty() && !out.contains(&name) {
            out.push(name)
        }
    }
    out
}
fn battery() -> Option<(u8, &'static str)> {
    for p in entries("/sys/class/power_supply") {
        if read(p.join("type")) != "Battery" || read(p.join("scope")) == "Device" {
            continue;
        }
        let state = match read(p.join("status")).as_str() {
            "Charging" => "charging",
            "Full" | "Not charging" => "plugged in",
            _ => "",
        };
        return Some((read(p.join("capacity")).parse().ok()?, state));
    }
    None
}
pub fn collect() -> Facts {
    let os = read("/etc/os-release");
    let cpu = read("/proc/cpuinfo");
    let mem = read("/proc/meminfo");
    let total = number(value(&mem, "MemTotal:"));
    let free = number(value(&mem, "MemAvailable:"));
    let host = model(read("/sys/devices/virtual/dmi/id/product_name"), || {
        read("/sys/devices/virtual/dmi/id/board_name")
    });
    let mut f = Facts {
        ids: format!("{} {}", value(&os, "ID="), value(&os, "ID_LIKE=")),
        os: value(&os, "PRETTY_NAME=").into(),
        host: if host.is_empty() {
            read("/sys/firmware/devicetree/base/model")
        } else {
            host
        },
        kernel: read("/proc/sys/kernel/osrelease"),
        seconds: number(&read("/proc/uptime")),
        cpu: value(&cpu, "model name\t:").into(),
        cores: cpu.lines().filter(|l| l.starts_with("processor\t")).count() as u64,
        memory: (total.saturating_sub(free) * 1024, total * 1024),
        gpus: gpus(),
        battery: battery(),
        ..Default::default()
    };
    for p in entries("/sys/class/drm") {
        if read(p.join("status")) == "connected"
            && let Some(mode) = read(p.join("modes")).lines().next()
        {
            f.display = mode.replace('x', "×");
            break;
        }
    }
    packages(&mut f);
    f
}
#[test]
fn pci_vendor_boundary() {
    let ids = "10de  Nvidia\n\t1234  GA [RTX]\n8086  Intel\n\t4321  Other";
    assert_eq!(gpu(ids, "10de", "1234"), "NVIDIA RTX");
    assert_eq!(gpu(ids, "10de", "4321"), "NVIDIA GPU");
}
