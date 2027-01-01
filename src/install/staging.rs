//! Shared by the standalone installer copy and updater swap test targets.
use std::{fs, path::{Path, PathBuf}};

pub(crate) const SLOTS: u8 = 100;

// A scheduled sweep can overlap an install. If access is denied or a PID has
// been reused, leave the file for another sweep rather than guessing.
pub(crate) fn owner_gone(pid: u32) -> bool {
    use std::os::windows::io::{FromRawHandle, OwnedHandle, RawHandle};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> RawHandle;
    }
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const ERROR_INVALID_PARAMETER: i32 = 87;
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return std::io::Error::last_os_error().raw_os_error() == Some(ERROR_INVALID_PARAMETER);
    }
    // OpenProcess returned a new, non-null handle owned by this call.
    drop(unsafe { OwnedHandle::from_raw_handle(handle) });
    false
}

/// Only regular files with the exact suffix reserved by put, for this target alone.
pub(crate) fn leftovers(dst: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(name)) = (dst.parent(), dst.file_name()) else { return vec![] };
    let prefix = format!("{}.install-", name.to_string_lossy()).to_lowercase();
    fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|entry| {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let suffix = name.strip_prefix(&prefix)?;
        let (pid, slot) = suffix.split_once('-')?;
        let pid = pid.parse::<u32>().ok()?;
        let slot = slot.parse::<u8>().ok()?;
        if pid == 0 || slot >= SLOTS || suffix != format!("{pid}-{slot}") { return None; }
        (entry.file_type().ok()?.is_file() && owner_gone(pid)).then(|| entry.path())
    }).collect()
}

pub(crate) fn with_ext(p: &Path, ext: &str) -> PathBuf {
    PathBuf::from(format!("{}.{ext}", p.display()))
}

/// A free name for the old file: a previous `.old` may still belong to a running program.
pub(crate) fn aside(dst: &Path) -> PathBuf {
    olds(dst).iter().for_each(|(_, p)| drop(fs::remove_file(p)));
    let Some((last, _)) = olds(dst).pop() else { return with_ext(dst, "old") };
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    with_ext(dst, &format!("old{}", t.max(last.saturating_add(1)))) // the newest also when the clock was set back
}

// Integer parsing alone also accepts a leading plus and padding, which the updater never writes.
pub(crate) fn positive_decimal(s: &str) -> bool {
    !s.is_empty() && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit())
}

/// The files `aside` has made for `dst`, the newest last.
pub(crate) fn olds(dst: &Path) -> Vec<(u64, PathBuf)> {
    let (Some(dir), Some(name)) = (dst.parent(), dst.file_name()) else { return vec![] };
    let prefix = format!("{}.old", name.to_string_lossy()).to_lowercase();
    let mut v: Vec<(u64, PathBuf)> = fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().to_lowercase();
        let t = n.strip_prefix(&prefix)?;
        // aside writes only a bare .old or a positive decimal number without padding.
        if (!t.is_empty() && !positive_decimal(t)) || !e.file_type().ok()?.is_file() { return None; }
        Some((if t.is_empty() { 0 } else { t.parse().ok()? }, e.path()))
    }).collect();
    v.sort();
    v
}
