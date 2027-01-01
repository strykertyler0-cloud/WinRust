//! Where each program of the setup lives once installed, and whether an installed one differs from the setup's copy.
use crate::*;

/// Where a file of the setup lives once installed (debloat.exe in two places). Names are the ones in payload.txt.
pub(super) fn targets(name: &str) -> Vec<PathBuf> {
    let pf = program_files();
    match name {
        "WinRust.exe" => vec![i18n::install::self_exe()],
        "rs.exe" | "rs-launcher.exe" => vec![prog_dir().join(name)],
        "Task manager.exe" => vec![tm_dir().join("rtaskmgr-win32.exe")],
        "rs-du.exe" => vec![tm_dir().join(name)],
        "debloat.exe" => vec![tm_dir().join(name), db_dir().join(name)],
        "topbar.exe" | "reshell.exe" | "oxid-settings.exe" => vec![bar_dir().join(name)],
        "rust-explorer.exe" => vec![rx_dir().join(name), files_dir().join(FILES_EXE)],
        "rs-shell.exe" => vec![rx_dir().join(name)],
        "rs-wallpaper.exe" => vec![st_dir().join(name)],
        "wintools.exe" => vec![wt_dir().join(name)],
        "wiztree.exe" => vec![wz_dir().join(name)], // never Program Files\wiztree: that path is also the real WizTree.exe (#410)
        "photoview.exe" | "rust-settings.exe" | "rust-shortcuts.exe" | "purge.exe" => vec![pf.join(name.trim_end_matches(".exe")).join(name)],
        _ => vec![],
    }
}

/// The payload exes each updatable (non-cleanup) plugin installs, with the paths they live at.
/// Used to tell whether an installed component differs from the copy this installer carries (the Update page).
fn plugin_files(plugin: &str) -> Vec<(&'static str, PathBuf)> {
    match plugin {
        "rust-search" => vec![("rs.exe", prog_dir().join("rs.exe")), ("rs-launcher.exe", prog_dir().join("rs-launcher.exe"))],
        "rtaskmgr-win32" => vec![("Task manager.exe", tm_dir().join("rtaskmgr-win32.exe")), ("rs-du.exe", tm_dir().join("rs-du.exe")), ("debloat.exe", tm_dir().join("debloat.exe"))],
        "topbar" => vec![("topbar.exe", bar_dir().join("topbar.exe")), ("reshell.exe", bar_dir().join("reshell.exe")), ("oxid-settings.exe", bar_dir().join("oxid-settings.exe")), ("rs-du.exe", tm_dir().join("rs-du.exe"))],
        "rust-explorer" => vec![("rust-explorer.exe", rx_dir().join("rust-explorer.exe")), ("rs-shell.exe", rx_dir().join("rs-shell.exe"))],
        "rust-explorer-app" => vec![("rust-explorer.exe", files_dir().join(FILES_EXE))],
        "wintools" => vec![("wintools.exe", wt_dir().join("wintools.exe"))],
        "wiztree" => vec![("wiztree.exe", wz_dir().join("wiztree.exe"))],
        "photoview" => vec![("photoview.exe", pv_dir().join("photoview.exe"))],
        "rust-settings" => vec![("rust-settings.exe", st_dir().join("rust-settings.exe")), ("rs-wallpaper.exe", st_dir().join("rs-wallpaper.exe"))],
        "rust-shortcuts" => vec![("rust-shortcuts.exe", ks_dir().join("rust-shortcuts.exe"))],
        _ => vec![],
    }
}

fn embedded_hashes() -> &'static std::collections::HashMap<&'static str, String> {
    static CACHE: std::sync::OnceLock<std::collections::HashMap<&'static str, String>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| PAYLOAD.iter().map(|(n, bytes)| (*n, i18n::hash::sha256_hex(bytes))).collect())
}

/// Per-refresh check: reads `disk_payload()` once, caches embedded payload digests
/// across the process, and caches on-disk file hashes within a single `refresh()` pass (e.g. shared `rs-du.exe`).
pub(crate) struct StaleCheck {
    disk_dir: Option<PathBuf>,
    expected_cache: std::collections::HashMap<String, Option<String>>,
    installed_cache: std::collections::HashMap<PathBuf, Option<String>>,
}

impl StaleCheck {
    pub(crate) fn new() -> Self {
        Self {
            disk_dir: disk_payload(),
            expected_cache: std::collections::HashMap::new(),
            installed_cache: std::collections::HashMap::new(),
        }
    }

    /// Whether a component's installed files are missing, unreadable, or differ from the copies this installer
    /// carries (#1411).
    pub(crate) fn is_stale(&mut self, plugin: &str) -> bool {
        let disk_dir = &self.disk_dir;
        let expected_cache = &mut self.expected_cache;
        let installed_cache = &mut self.installed_cache;
        let mut expected = |name: &str| {
            expected_cache
                .entry(name.to_string())
                .or_insert_with(|| {
                    if let Some(bytes) = disk_dir.as_ref().and_then(|d| fs::read(d.join(name)).ok()) {
                        return Some(i18n::hash::sha256_hex(&bytes));
                    }
                    embedded_hashes().get(name).cloned()
                })
                .clone()
        };
        let mut installed = |path: &Path| {
            installed_cache
                .entry(path.to_path_buf())
                .or_insert_with(|| fs::read(path).ok().map(|b| i18n::hash::sha256_hex(&b)))
                .clone()
        };
        differs(&plugin_files(plugin), &mut expected, &mut installed)
    }
}

/// `expected` maps a name to its SHA-256; names absent from the setup are ignored so they cannot loop.
fn differs(
    files: &[(&str, PathBuf)],
    expected: &mut impl FnMut(&str) -> Option<String>,
    installed: &mut impl FnMut(&Path) -> Option<String>,
) -> bool {
    files.iter().any(|(name, path)| expected(name).is_some_and(|sha| installed(path).as_deref() != Some(sha.as_str())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_program_of_the_setup_has_a_place() {
        for (name, _) in PAYLOAD.iter() {
            assert!(!targets(name).is_empty(), "{name}");
        }
    }

    #[test]
    fn a_missing_or_other_file_differs_and_an_unknown_one_does_not() {
        let file = [("a.exe", PathBuf::from("a"))];
        let check = |carried: Option<&str>, on_disk: Option<&str>| {
            differs(&file, &mut |_| carried.map(Into::into), &mut |_| on_disk.map(Into::into))
        };
        assert!(!check(Some("1"), Some("1")));
        assert!(check(Some("1"), Some("2")) && check(Some("1"), None));
        assert!(!check(None, Some("2")));
    }
}
