use super::*;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    Storage::FileSystem::*,
    System::{Console::*, Diagnostics::ToolHelp::*, Power::*, Registry::*, SystemInformation::*},
};

pub fn enable_color() -> bool {
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0;
        GetConsoleMode(h, &mut mode) != 0
            && SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn decode(s: &[u16]) -> String {
    String::from_utf16_lossy(s.split(|&v| v == 0).next().unwrap())
        .trim()
        .into()
}
fn reg(path: &str, name: &str) -> String {
    let mut buf = [0u16; 256];
    let mut len = size_of_val(&buf) as u32;
    // RegGetValueW takes a byte length even for UTF-16 values.
    let mut kind = 0;
    let rc = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            wide(path).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_SZ | RRF_RT_REG_DWORD,
            &mut kind,
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if rc != 0 {
        return String::new();
    }
    if kind == REG_DWORD {
        return (buf[0] as u32 | ((buf[1] as u32) << 16)).to_string();
    }
    decode(&buf)
}
fn parent() -> String {
    // Rewind the same snapshot to find the parent without copying every name.
    unsafe {
        let h = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if h == INVALID_HANDLE_VALUE {
            return String::new();
        }
        let mut e = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut pid = std::process::id();
        let mut result = String::new();
        for pass in 0..2 {
            let mut ok = Process32FirstW(h, &mut e);
            while ok != 0 && e.th32ProcessID != pid {
                ok = Process32NextW(h, &mut e)
            }
            if ok == 0 {
                break;
            }
            if pass == 1 {
                result = decode(&e.szExeFile).trim_end_matches(".exe").into()
            }
            pid = e.th32ParentProcessID;
        }
        CloseHandle(h);
        result
    }
}
pub fn collect() -> Facts {
    let version = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let bios = r"HARDWARE\DESCRIPTION\System\BIOS";
    let build = reg(version, "CurrentBuild");
    let mut product = reg(version, "ProductName");
    if build.parse::<u32>().unwrap_or_default() >= 22000 {
        product = product.replace("Windows 10", "Windows 11")
    }
    let mut f = Facts {
        ids: "windows".into(),
        os: format!("{product} {}", reg(version, "DisplayVersion"))
            .trim()
            .into(),
        host: model(reg(bios, "SystemProductName"), || {
            reg(bios, "BaseBoardProduct")
        }),
        kernel: format!("NT 10.0.{build}.{}", reg(version, "UBR")),
        shell: parent(),
        cpu: reg(
            r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            "ProcessorNameString",
        ),
        cores: var("NUMBER_OF_PROCESSORS").parse().unwrap_or_default(),
        ..Default::default()
    };
    let scoop = env::var("SCOOP").unwrap_or_else(|_| var("USERPROFILE") + r"\scoop");
    let choco =
        env::var("ChocolateyInstall").unwrap_or_else(|_| var("ProgramData") + r"\chocolatey");
    f.directory("scoop", &(scoop + r"\apps"), |s| s != "scoop");
    f.directory("choco", &(choco + r"\lib"), |s| !s.starts_with('.'));
    // Win32 fills caller-owned structures. Initialize required size fields
    // and only consume output after each successful call.
    unsafe {
        f.seconds = GetTickCount64() / 1000;
        let mut mem = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem) != 0 {
            f.memory = (mem.ullTotalPhys - mem.ullAvailPhys, mem.ullTotalPhys)
        }
        let mut mode = DEVMODEW {
            dmSize: size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        if EnumDisplaySettingsW(null(), ENUM_CURRENT_SETTINGS, &mut mode) != 0 {
            f.display = display(
                mode.dmPelsWidth as usize,
                mode.dmPelsHeight as usize,
                mode.dmDisplayFrequency,
            )
        }
        let mut device = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        for i in 0.. {
            if EnumDisplayDevicesW(null(), i, &mut device, 0) == 0 {
                break;
            }
            let name = clean(&decode(&device.DeviceString));
            if !name.is_empty() && !f.gpus.contains(&name) {
                f.gpus.push(name)
            }
        }
        let drives = GetLogicalDrives();
        for i in 0..26 {
            if drives & (1 << i) == 0 {
                continue;
            }
            let letter = (b'A' + i) as char;
            let path = wide(&format!("{letter}:\\"));
            let (mut free, mut total) = (0, 0);
            if GetDriveTypeW(path.as_ptr()) == 3
                && GetDiskFreeSpaceExW(path.as_ptr(), &mut free, &mut total, null_mut()) != 0
            {
                f.disks
                    .push((format!("{letter}: "), total.saturating_sub(free), total))
            }
        }
        let mut p = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut p) != 0
            && p.BatteryFlag & 128 == 0
            && p.BatteryLifePercent <= 100
        {
            f.battery = Some((
                p.BatteryLifePercent,
                if p.BatteryFlag & 8 != 0 {
                    "charging"
                } else if p.ACLineStatus == 1 {
                    "plugged in"
                } else {
                    ""
                },
            ))
        }
    }
    f
}
