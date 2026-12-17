// SPDX-License-Identifier: LicenseRef-HyperL-Community-1.0
//! Fail closed on missing observations. A reservation coordinates participating
//! operations in one process. It does not reserve physical pages in the OS.
use std::{
    io,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

pub const MIB: u64 = 1024 * 1024;
const MOBILE: bool = cfg!(any(target_os = "android", target_os = "ios"));
static CLAIMED: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub total: u64,
    pub available: u64,
    pub pressure: bool,
}
fn invalid() -> io::Error {
    io::Error::other("HyperL could not measure memory safely")
}
// Percentages bound estimated combined usage, never an allocation target.
fn device_limit(total: u64, mobile: bool) -> u64 {
    let gib = total.div_ceil(1024 * MIB);
    match (mobile, gib) {
        (true, 0..=4) => 75,
        (true, 5..=8) => 80,
        (true, _) => 85,
        (false, 0..=4) => 80,
        (false, 5..=8) => 85,
        (false, 9..=16) => 90,
        _ => 95,
    }
}
pub fn ceiling(default: u64) -> u64 {
    match std::env::var("HYPERL_MAX_USAGE_PERCENT") {
        Ok(s) => s
            .parse::<u64>()
            .ok()
            .filter(|n| (50..=95).contains(n))
            .unwrap_or(0)
            .min(default),
        Err(std::env::VarError::NotPresent) => default.min(95),
        _ => 0,
    }
}
fn keep(total: u64, limit: u64) -> u64 {
    total - ((total as u128 * limit.min(95) as u128) / 100) as u64
}
impl Snapshot {
    pub fn limit(self) -> u64 {
        ceiling(device_limit(self.total, MOBILE))
    }
    pub fn margin(self) -> u64 {
        keep(self.total, self.limit()).max(if MOBILE { 128 * MIB } else { 64 * MIB })
    }
    pub fn report(self) -> String {
        format!("total_bytes={} available_bytes={} budget_bytes={} pressure={} max_usage_percent={} reserve_bytes={} protected_bytes={}",
            self.total,self.available,self.headroom(),self.pressure,self.limit(),self.margin(),self.available.saturating_sub(self.headroom()))
    }
    pub fn budget(self) -> u64 {
        if self.pressure || self.total == 0 || self.available > self.total {
            return 0;
        }
        let spare = self.available.saturating_sub(self.margin());
        if MOBILE {
            (spare / 3).min(self.total / 8).min(512 * MIB)
        } else {
            spare / 2
        }
    }
    pub fn headroom(self) -> u64 {
        self.budget()
            .saturating_sub(CLAIMED.load(Ordering::Acquire))
    }
    pub fn workers(self, requested: usize, bytes: u64) -> usize {
        let by_ram = self.headroom().saturating_sub(bytes) / (4 * MIB);
        requested
            .min(if MOBILE { 4 } else { 64 })
            .min(by_ram.min(64) as usize)
    }
}
pub fn snapshot() -> io::Result<Snapshot> {
    let s = platform::read()?;
    if s.limit() == 0 {
        return Err(io::Error::other(
            "HYPERL_MAX_USAGE_PERCENT must be 50 through 95",
        ));
    }
    if s.total == 0 || s.available > s.total {
        return Err(invalid());
    }
    Ok(s)
}
pub fn check(bytes: u64) -> io::Result<()> {
    let s = snapshot()?;
    if s.budget() < bytes.max(1) {
        return Err(io::Error::new(
            io::ErrorKind::OutOfMemory,
            format!(
                "HyperL stopped for memory pressure (available {} MiB, requested {} MiB)",
                s.available / MIB,
                bytes.div_ceil(MIB)
            ),
        ));
    }
    Ok(())
}
pub struct Reservation(u64);
impl Drop for Reservation {
    fn drop(&mut self) {
        CLAIMED.fetch_sub(self.0, Ordering::AcqRel);
    }
}
#[allow(deprecated)] // Keep compatibility with Rust versions before try_update.
pub fn reserve(bytes: u64) -> io::Result<Reservation> {
    let limit = snapshot()?.budget();
    CLAIMED
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |used| {
            used.checked_add(bytes).filter(|n| bytes > 0 && *n <= limit)
        })
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::OutOfMemory,
                "Insufficient shared HyperL memory budget",
            )
        })?;
    Ok(Reservation(bytes))
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::{mem, sync::OnceLock};
    fn sysctl<T: Default>(name: &std::ffi::CStr) -> io::Result<T> {
        let mut data = T::default();
        let mut size = mem::size_of::<T>();
        // Both callers use the matching integer width of the Darwin sysctl.
        let rc = unsafe {
            libc::sysctlbyname(
                name.as_ptr(),
                (&mut data as *mut T).cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc != 0 || size != mem::size_of::<T>() {
            return Err(invalid());
        }
        Ok(data)
    }
    pub fn read() -> io::Result<Snapshot> {
        static HOST: OnceLock<libc::mach_port_t> = OnceLock::new();
        #[allow(deprecated)]
        let host = *HOST.get_or_init(|| unsafe { libc::mach_host_self() });
        let total = sysctl::<u64>(c"hw.memsize")?;
        let pressure = sysctl::<i32>(c"kern.memorystatus_vm_pressure_level")? != 1;
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        let mut count = libc::HOST_VM_INFO64_COUNT;
        // HOST_VM_INFO64 returns one vm_statistics64, in natural_t units.
        let mut vm = mem::MaybeUninit::<libc::vm_statistics64>::zeroed();
        let rc = unsafe {
            libc::host_statistics64(
                host,
                libc::HOST_VM_INFO64,
                vm.as_mut_ptr().cast(),
                &mut count,
            )
        };
        // Older macOS revisions return a shorter record. We only read the
        // free and inactive fields in the common four-word prefix.
        if page <= 0 || rc != libc::KERN_SUCCESS || count < 4 {
            return Err(invalid());
        }
        let vm = unsafe { vm.assume_init() };
        let available = (u64::from(vm.free_count) + u64::from(vm.inactive_count))
            .checked_mul(page as u64)
            .ok_or_else(invalid)?;
        Ok(Snapshot {
            total,
            available,
            pressure,
        })
    }
}
#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    pub fn read() -> io::Result<Snapshot> {
        let mut m = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
            return Err(invalid());
        }
        Ok(Snapshot {
            total: m.ullTotalPhys,
            available: m.ullAvailPhys.min(m.ullAvailPageFile),
            pressure: m.dwMemoryLoad >= 92,
        })
    }
}
#[cfg(any(target_os = "linux", target_os = "android", test))]
mod procfs {
    use super::*;
    pub fn parse(text: &str) -> io::Result<Snapshot> {
        let field = |key: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(key))
                .and_then(|s| s.trim().strip_suffix("kB"))
                .and_then(|s| s.trim().parse::<u64>().ok())
                .and_then(|n| n.checked_mul(1024))
                .ok_or_else(invalid)
        };
        let total = field("MemTotal:")?;
        let available = field("MemAvailable:")?;
        if total == 0 || available > total {
            return Err(invalid());
        }
        Ok(Snapshot {
            total,
            available,
            pressure: false,
        })
    }
    #[cfg(any(target_os = "linux", test))]
    pub fn constrain(s: &mut Snapshot, limit: u64, used: u64) {
        s.total = s.total.min(limit);
        s.available = s.available.min(limit.saturating_sub(used));
    }
}
#[cfg(any(target_os = "linux", target_os = "android"))]
mod platform {
    use super::*;
    use std::fs;
    pub fn read() -> io::Result<Snapshot> {
        let mut s = procfs::parse(&fs::read_to_string("/proc/meminfo")?)?;
        #[cfg(target_os = "linux")]
        {
            let cg = fs::read_to_string("/proc/self/cgroup")?;
            for row in cg.lines() {
                let mut parts = row.splitn(3, ':');
                let _ = parts.next();
                let controllers = parts.next().ok_or_else(invalid)?;
                let v2 = controllers.is_empty();
                if !v2 && !controllers.split(',').any(|c| c == "memory") {
                    continue;
                }
                let root = Path::new(if v2 {
                    "/sys/fs/cgroup"
                } else {
                    "/sys/fs/cgroup/memory"
                });
                let relative = parts.next().ok_or_else(invalid)?.trim_start_matches('/');
                let mut dir = root.to_path_buf();
                for c in Path::new(relative).components() {
                    if let std::path::Component::Normal(n) = c {
                        dir.push(n);
                    }
                }
                while dir.starts_with(root) {
                    let file = dir.join(if v2 {
                        "memory.max"
                    } else {
                        "memory.limit_in_bytes"
                    });
                    match fs::read_to_string(file) {
                        Ok(max) if max.trim() != "max" => {
                            let current = fs::read_to_string(dir.join(if v2 {
                                "memory.current"
                            } else {
                                "memory.usage_in_bytes"
                            }))?;
                            procfs::constrain(
                                &mut s,
                                max.trim().parse().map_err(|_| invalid())?,
                                current.trim().parse().map_err(|_| invalid())?,
                            );
                        }
                        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                        _ => {}
                    }
                    if !dir.pop() {
                        break;
                    }
                }
            }
        }
        #[cfg(target_os = "android")]
        {
            // Android shares graphics memory with apps. Keep a per-job ceiling
            // even if the kernel reports most of the phone as reclaimable.
            s.pressure = s.available < s.total / 6;
        }
        Ok(s)
    }
}
#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    target_os = "windows"
)))]
mod platform {
    use super::*;
    pub fn read() -> io::Result<Snapshot> {
        Err(invalid())
    }
}

// Check the actual destination volume, never count filesystem space as RAM.
pub fn storage(folder: &Path) -> io::Result<(u64, u64)> {
    #[cfg(unix)]
    let (free, total) = {
        use std::os::unix::ffi::OsStrExt;
        let name = std::ffi::CString::new(folder.as_os_str().as_bytes())?;
        let mut st = std::mem::MaybeUninit::<libc::statvfs>::uninit();
        if unsafe { libc::statvfs(name.as_ptr(), st.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let st = unsafe { st.assume_init() };
        let unit = st.f_frsize as u64;
        (
            (st.f_bavail as u64).checked_mul(unit).ok_or_else(invalid)?,
            (st.f_blocks as u64).checked_mul(unit).ok_or_else(invalid)?,
        )
    };
    #[cfg(windows)]
    let (free, total) = {
        use std::os::windows::ffi::OsStrExt;
        let path: Vec<_> = folder
            .canonicalize()?
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect();
        let mut bytes = 0;
        let mut total = 0;
        if unsafe {
            windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
                path.as_ptr(),
                &mut bytes,
                &mut total,
                std::ptr::null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        (bytes, total)
    };
    #[cfg(not(any(unix, windows)))]
    let (free, total) = (0u64, 0u64);
    if total == 0 || free > total {
        return Err(invalid());
    }
    let reserve =
        keep(total, if MOBILE { 90 } else { 95 }).max(if MOBILE { 512 * MIB } else { 256 * MIB });
    Ok((free, reserve))
}
pub fn disk_check(folder: &Path, bytes: u64) -> io::Result<()> {
    let (free, reserve) = storage(folder)?;
    if free < bytes.checked_add(reserve).ok_or_else(invalid)? {
        return Err(io::Error::other(
            "Insufficient free storage after safety reserve",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn margins_follow_the_device() {
        assert_eq!(device_limit(4 * 1024 * MIB, true), 75);
        assert_eq!(device_limit(12 * 1024 * MIB, true), 85);
        assert_eq!(device_limit(16 * 1024 * MIB, false), 90);
        assert_eq!(device_limit(128 * 1024 * MIB, false), 95);
        assert_eq!(keep(101, 100), 6);
        let mut s = Snapshot {
            total: 16 * 1024 * MIB,
            available: 1024 * MIB,
            pressure: false,
        };
        assert_eq!(s.budget(), 0);
        s.available = 6 * 1024 * MIB;
        assert!(s.budget() <= s.available.saturating_sub(s.margin()));
        assert!(s.report().contains("reserve_bytes="));
    }
    #[test]
    fn reject_missing_and_overflow() {
        for t in [
            "",
            "MemTotal: 1 kB",
            "MemTotal: 1 kB\nMemAvailable: 2 kB",
            "MemTotal: 32 kB\nMemAvailable: 18446744073709551615 kB",
        ] {
            assert!(procfs::parse(t).is_err());
        }
    }
    #[test]
    fn container_and_pressure() {
        let mut s = procfs::parse("MemTotal: 8388608 kB\nMemAvailable: 4194304 kB").unwrap();
        assert!(s.workers(8, MIB) > 0);
        procfs::constrain(&mut s, 512 * MIB, 511 * MIB);
        assert_eq!(s.budget(), 0);
        assert_eq!(s.workers(8, MIB), 0);
        s.available = s.total;
        s.pressure = true;
        assert_eq!(s.budget(), 0);
    }
    #[test]
    fn host_and_release() {
        let s = snapshot().unwrap();
        assert!(s.total > 0 && s.available <= s.total && s.budget() < s.total);
        assert!(reserve(u64::MAX).is_err());
        let guard = reserve(MIB).unwrap();
        assert_eq!(CLAIMED.load(Ordering::Acquire), MIB);
        drop(guard);
        assert_eq!(CLAIMED.load(Ordering::Acquire), 0);
        assert!(disk_check(Path::new("."), u64::MAX).is_err());
    }
}
