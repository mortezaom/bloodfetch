mod logos;
#[cfg_attr(target_os = "macos", path = "macos.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
#[cfg_attr(windows, path = "windows.rs")]
mod platform;
use std::{
    env,
    fmt::Write as _,
    io::{self, IsTerminal, Write},
};

fn var(k: &str) -> String {
    env::var(k).unwrap_or_default()
}
#[derive(Default)]
struct Facts {
    ids: String,
    os: String,
    host: String,
    kernel: String,
    seconds: u64,
    packages: Vec<String>,
    shell: String,
    display: String,
    cpu: String,
    cores: u64,
    gpus: Vec<String>,
    memory: (u64, u64),
    disks: Vec<(String, u64, u64)>,
    battery: Option<(u8, &'static str)>,
}
impl Facts {
    fn count(&mut self, name: &str, n: usize) {
        if n > 0 {
            self.packages.push(format!("{n} {name}"))
        }
    }
    fn directory(&mut self, name: &str, path: &str, keep: impl Fn(&str) -> bool) {
        self.count(
            name,
            std::fs::read_dir(path)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|e| keep(&e.file_name().to_string_lossy()))
                .count(),
        )
    }
}
#[cfg(unix)]
fn hostname() -> String {
    let mut b = [0u8; 256];
    // gethostname writes at most b.len() bytes.
    if unsafe { libc::gethostname(b.as_mut_ptr().cast(), b.len()) } != 0 {
        return "localhost".into();
    }
    String::from_utf8_lossy(b.split(|&v| v == 0).next().unwrap()).into_owned()
}
#[cfg(unix)]
fn root_disk() -> Option<(String, u64, u64)> {
    let mut s = std::mem::MaybeUninit::uninit();
    // statvfs initializes the platform-specific structure on success.
    let s = unsafe {
        if libc::statvfs(c"/".as_ptr(), s.as_mut_ptr()) != 0 {
            return None;
        }
        s.assume_init()
    };
    #[cfg(target_os = "linux")]
    let (total, free) = (s.f_blocks, s.f_bfree);
    #[cfg(target_os = "macos")]
    let (total, free) = (u64::from(s.f_blocks), u64::from(s.f_bfree));
    Some((
        String::new(),
        total.saturating_sub(free) * s.f_frsize,
        total * s.f_frsize,
    ))
}
#[cfg(not(target_os = "macos"))]
fn model(product: String, board: impl FnOnce() -> String) -> String {
    if matches!(
        product.as_str(),
        "" | "System Product Name" | "Default string"
    ) || product.contains("O.E.M.")
    {
        board()
    } else {
        product
    }
}
#[cfg(not(target_os = "linux"))]
fn display(w: usize, h: usize, hz: u32) -> String {
    if hz == 0 {
        format!("{w}×{h}")
    } else {
        format!("{w}×{h} {hz} Hz")
    }
}
fn clean(s: &str) -> String {
    s.replace("(R)", "")
        .replace("(TM)", "")
        .replace("(tm)", "")
        .trim()
        .into()
}
fn uptime(s: u64) -> String {
    let mut out = String::new();
    for (n, suffix) in [(s / 86400, "d "), (s / 3600 % 24, "h "), (s / 60 % 60, "m")] {
        if n > 0 || (s > 0 && suffix == "m") {
            write!(out, "{n}{suffix}").unwrap()
        }
    }
    out
}
#[derive(Default)]
struct Theme {
    red: &'static str,
    stamp: &'static str,
    reset: &'static str,
}
impl Theme {
    fn detect() -> Self {
        if !io::stdout().is_terminal() || !var("NO_COLOR").is_empty() {
            return Self::default();
        }
        #[cfg(windows)]
        if !platform::enable_color() {
            return Self::default();
        }
        let term = var("TERM");
        let old = var("TERM_PROGRAM") == "Apple_Terminal"
            || term == "linux"
            || term.starts_with("screen")
            || term.starts_with("rxvt");
        if !cfg!(windows) && old && !matches!(var("COLORTERM").as_str(), "truecolor" | "24bit") {
            Self {
                red: "\x1b[1;38;5;160m",
                stamp: "\x1b[1;38;5;232;48;5;160m",
                reset: "\x1b[0m",
            }
        } else {
            Self {
                red: "\x1b[1;38;2;220;31;58m",
                stamp: "\x1b[1;38;2;10;10;10;48;2;220;31;58m",
                reset: "\x1b[0m",
            }
        }
    }
    fn percent(&self, n: u64, warn: bool) -> String {
        if warn {
            format!("{}{n}%{}", self.stamp, self.reset)
        } else {
            format!("{n}%")
        }
    }
    fn usage(&self, (used, total): (u64, u64), disk: bool) -> String {
        if total < 1024 {
            return String::new();
        }
        let size = |n: u64| {
            if disk {
                ((n + (1 << 29)) >> 30).to_string()
            } else {
                let v = ((n >> 20) * 10 + 512) / 1024;
                format!("{}.{}", v / 10, v % 10)
            }
        };
        let p = (used / 1024 * 100 + total / 2048) / (total / 1024);
        format!(
            "{}/{} GiB {}",
            size(used),
            size(total),
            self.percent(p, p >= 90)
        )
    }
}
fn render(f: Facts, title: &str, terminal: &str, t: Theme) -> String {
    let logo = f
        .ids
        .split_whitespace()
        .find_map(logos::logo_of)
        .unwrap_or(&logos::DROP);
    let width = logo.iter().map(|s| s.chars().count()).max().unwrap();
    let arch = match env::consts::ARCH {
        "aarch64" => "arm64",
        a => a,
    };
    let mut cpu = clean(f.cpu.split(" @ ").next().unwrap())
        .replace(" CPU", "")
        .replace(" Processor", "");
    if !cpu.is_empty() && f.cores > 0 {
        write!(cpu, " ({})", f.cores).unwrap()
    }
    let disks = f
        .disks
        .into_iter()
        .filter(|d| d.2 >= 1024)
        .map(|(name, u, n)| name + &t.usage((u, n), true))
        .collect::<Vec<_>>()
        .join(", ");
    let facts = [
        (
            "os",
            if f.os.is_empty() {
                f.os
            } else {
                format!("{} {arch}", f.os)
            },
        ),
        ("host", f.host),
        ("kernel", f.kernel),
        ("uptime", uptime(f.seconds)),
        ("packages", f.packages.join(", ")),
        (
            "shell",
            if f.shell.is_empty() || terminal.is_empty() {
                f.shell + terminal
            } else {
                format!("{} in {terminal}", f.shell)
            },
        ),
        ("display", f.display),
        ("cpu", cpu),
        ("gpu", f.gpus.join(" + ")),
        ("memory", t.usage(f.memory, false)),
        ("disk", disks),
        (
            "battery",
            f.battery
                .map(|(p, state)| {
                    format!(
                        "{} {state}",
                        t.percent(p.into(), p <= 20 && state.is_empty())
                    )
                })
                .unwrap_or_default(),
        ),
    ];
    let mut rows = facts.into_iter().filter(|(_, v)| !v.is_empty()).peekable();
    let Theme { red, stamp, reset } = t;
    let mut out = String::with_capacity(1536);
    if !red.is_empty() {
        out.push_str("\x1b[?7l")
    }
    out.push('\n');
    let mut i = 0;
    while i < logo.len() || rows.peek().is_some() {
        let row = logo.get(i).copied().unwrap_or("");
        write!(
            out,
            "  {red}{row}{reset}{:pad$}   ",
            "",
            pad = width - row.chars().count()
        )
        .unwrap();
        if i == 0 {
            write!(out, "{stamp} {title} {reset}").unwrap()
        } else if let Some((label, value)) = rows.next() {
            write!(
                out,
                "{red}{label}{reset}{:pad$}{value}",
                "",
                pad = 10 - label.len()
            )
            .unwrap()
        }
        out.truncate(out.trim_end_matches(' ').len());
        out.push('\n');
        i += 1;
    }
    out.push('\n');
    if !red.is_empty() {
        out.push_str("\x1b[?7h")
    }
    out
}
fn main() -> io::Result<()> {
    if env::args_os().nth(1).as_deref() == Some("--version".as_ref()) {
        return writeln!(io::stdout(), "bloodfetch {}", env!("CARGO_PKG_VERSION"));
    }
    #[cfg(windows)]
    let f = platform::collect();
    #[cfg(unix)]
    let mut f = platform::collect();
    #[cfg(unix)]
    {
        f.shell = var("SHELL").rsplit('/').next().unwrap().into();
        f.disks.extend(root_disk());
    }
    #[cfg(windows)]
    let host = var("COMPUTERNAME");
    #[cfg(unix)]
    let host = hostname();
    let user = var(if cfg!(windows) { "USERNAME" } else { "USER" });
    let title = if user.is_empty() {
        host
    } else {
        format!("{user}@{host}")
    };
    let mut terminal = var("TERM_PROGRAM");
    if terminal.is_empty() {
        terminal = if var("WT_SESSION").is_empty() {
            var("TERM")
        } else {
            "Windows Terminal".into()
        }
    }
    io::stdout()
        .lock()
        .write_all(render(f, &title, &terminal, Theme::detect()).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duration() {
        assert_eq!(uptime(0), "");
        assert_eq!(uptime(59), "0m");
        assert_eq!(uptime(90060), "1d 1h 1m");
    }
    #[test]
    fn usage_rounding() {
        let t = Theme {
            stamp: "[",
            reset: "]",
            red: "",
        };
        assert_eq!(t.usage((1, 0), false), "");
        assert_eq!(t.usage((9 << 30, 10 << 30), false), "9.0/10.0 GiB [90%]");
        assert_eq!(t.usage((1 << 29, 2 << 30), true), "1/2 GiB 25%");
    }
    #[test]
    fn layout() {
        let f = Facts {
            host: "board".into(),
            packages: vec!["7 brew".into()],
            ..Default::default()
        };
        let output = render(f, "me@host", "", Theme::default());
        let lines: Vec<_> = output.split('\n').collect();
        assert_eq!(lines.len(), 14);
        assert_eq!(lines[1], "        ▗██▖          me@host");
        assert_eq!(lines[2], "       ▗████▖        host      board");
        assert_eq!(lines[3], "      ▄██████▄       packages  7 brew");
        assert_eq!(lines[11], "     ▝▀██████▀▘");
    }
    #[test]
    fn logo_fallback() {
        let f = Facts {
            ids: "bazzite fedora".into(),
            ..Default::default()
        };
        assert!(
            render(f, "title", "", Theme::default()).contains(logos::logo_of("fedora").unwrap()[1])
        );
    }
    #[test]
    fn battery_after_last_logo_row() {
        let f = Facts {
            os: "OS".into(),
            host: "a".into(),
            kernel: "b".into(),
            seconds: 1,
            packages: vec!["1 apk".into()],
            shell: "sh".into(),
            display: "hd".into(),
            cpu: "Example(R) CPU @ 2GHz".into(),
            cores: 4,
            gpus: vec!["gpu".into()],
            memory: (0, 1024),
            disks: vec![("".into(), 0, 1024)],
            battery: Some((20, "")),
            ..Default::default()
        };
        let s = render(
            f,
            "title",
            "term",
            Theme {
                red: "!",
                stamp: "[",
                reset: "]",
            },
        );
        assert!(s.contains("Example (4)"));
        assert!(s.contains("sh in term"));
        assert!(s.ends_with("!battery]   [20%]\n\n\x1b[?7h"));
    }
}
