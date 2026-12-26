use super::*;
use std::ffi::{CStr, c_void};

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn clock_gettime_nsec_np(clock: libc::clockid_t) -> u64;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayCopyDisplayMode(id: u32) -> *const c_void;
    fn CGDisplayModeGetPixelWidth(mode: *const c_void) -> usize;
    fn CGDisplayModeGetPixelHeight(mode: *const c_void) -> usize;
    fn CGDisplayModeGetRefreshRate(mode: *const c_void) -> f64;
    fn CGDisplayModeRelease(mode: *const c_void);
}
fn screen() -> String {
    // The copied mode stays valid until the matching release.
    unsafe {
        let m = CGDisplayCopyDisplayMode(CGMainDisplayID());
        if m.is_null() {
            return String::new();
        }
        let s = display(
            CGDisplayModeGetPixelWidth(m),
            CGDisplayModeGetPixelHeight(m),
            CGDisplayModeGetRefreshRate(m) as u32,
        );
        CGDisplayModeRelease(m);
        s
    }
}
fn sysctl(key: &CStr, buf: &mut [u8]) -> usize {
    let mut len = buf.len();
    // The kernel receives exactly the writable slice length, with no new value.
    if unsafe {
        libc::sysctlbyname(
            key.as_ptr(),
            buf.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    } == 0
    {
        len
    } else {
        0
    }
}
fn text(key: &CStr) -> String {
    let mut b = [0; 256];
    let n = sysctl(key, &mut b);
    String::from_utf8_lossy(&b[..n])
        .trim_end_matches('\0')
        .into()
}
fn number(key: &CStr) -> u64 {
    let mut b = [0; 8];
    if sysctl(key, &mut b) == 0 {
        return 0;
    }
    u64::from_le_bytes(b)
}
fn memory() -> (u64, u64) {
    // HOST_VM_INFO64 returns 32-bit words. Active, wired and compressed
    // pages are at offsets 1, 3 and 32 in vm_statistics64_data_t.
    let mut pages = [0i32; 38];
    let mut len = pages.len() as u32;
    #[allow(deprecated)]
    if unsafe { libc::host_statistics64(libc::mach_host_self(), 4, pages.as_mut_ptr(), &mut len) }
        != 0
        || len <= 32
    {
        return (0, 0);
    }
    let used = [1, 3, 32]
        .map(|i| pages[i] as u32 as u64)
        .iter()
        .sum::<u64>();
    (used * number(c"hw.pagesize"), number(c"hw.memsize"))
}
pub fn collect() -> Facts {
    let mut f = Facts {
        ids: "macos".into(),
        os: format!("macOS {}", text(c"kern.osproductversion")),
        host: text(c"hw.model"),
        kernel: format!("Darwin {}", text(c"kern.osrelease")),
        seconds: unsafe { clock_gettime_nsec_np(libc::CLOCK_MONOTONIC_RAW) } / 1_000_000_000,
        display: screen(),
        cpu: text(c"machdep.cpu.brand_string"),
        cores: number(c"hw.logicalcpu"),
        memory: memory(),
        ..Default::default()
    };
    for prefix in ["/opt/homebrew", "/usr/local"] {
        for (name, dir) in [("brew", "Cellar"), ("cask", "Caskroom")] {
            f.directory(name, &format!("{prefix}/{dir}"), |s| !s.starts_with('.'))
        }
    }
    f
}
