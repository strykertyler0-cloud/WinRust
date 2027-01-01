//! The installed copy of this setup and its entry in "Installed apps", and what older versions with an updater left behind.
use super::{parts::targets, swap};
use crate::*;
use i18n::install::{ARP_KEY as ARP, home, owned, self_exe, version_file};

/// After install / uninstall: the installed copy exists exactly while at least one plugin is installed. An antivirus can
/// take the search's exe; its uninstall still needs the journal in home() to give Windows Search back.
pub(crate) fn keep_own_copy() {
    remove_updater();
    if PLUGINS.iter().any(|p| (p.installed)()) || leftovers("rust-search") || leftovers("topbar") {
        sweep();
        soft("WinRust.exe", place_own());
        register();
        return;
    }
    soft(ARP, reg_del_tree(ARP));
    // removed from "Installed apps" this very copy runs from there: its own exe has to stay
    let own = env::current_exe().and_then(|p| p.canonicalize()).ok().zip(home().canonicalize().ok()).is_some_and(|(me, h)| me.starts_with(h));
    let r = swap::remove_dir(&home(), if own { 1 } else { 50 });
    if !own {
        soft("WinRust", r);
    }
}

/// The setup may be deleted after it ran; "Installed apps" removes WinRust with this copy. The same exe is left alone: this
/// runs after every plugin, and each swap of a running copy leaves an `.old` file.
fn place_own() -> Result<(), String> {
    let me = env::current_exe().map_err(|e| e.to_string())?;
    let to = self_exe();
    fs::create_dir_all(home()).map_err(|e| e.to_string())?;
    let same_file = me.canonicalize().ok().zip(to.canonicalize().ok()).is_some_and(|(a, b)| a == b);
    if !same_file && !swap::same_bytes(&me, &to) {
        if to.exists() { swap::swap_all(&me, std::slice::from_ref(&to))? } else { put(&me, &to)? }
    }
    fs::write(version_file(), current_line()).map_err(|e| format!("version.txt: {e}"))
}

fn current_line() -> String {
    format!("{}\r\n", super::current())
}

fn register() {
    let exe = self_exe().display().to_string();
    let uninstall = format!("\"{exe}\" rollback --yes --ask");
    let vals = [("DisplayName", "REG_SZ", "WinRust"), ("DisplayVersion", "REG_SZ", env!("CARGO_PKG_VERSION")), ("Publisher", "REG_SZ", "Lemxy"), ("DisplayIcon", "REG_SZ", &exe), ("UninstallString", "REG_SZ", &uninstall), ("NoModify", "REG_DWORD", "1"), ("NoRepair", "REG_DWORD", "1")];
    for (name, kind, data) in vals {
        soft(tr!("installer.no_entry_in_installed_apps"), run("reg", &["add", ARP, "/v", name, "/t", kind, "/d", data, "/f"]));
    }
}

/// Leftovers of earlier swaps whose program has exited since.
fn sweep() {
    for t in PAYLOAD.iter().map(|(n, _)| *n).chain(["WinRust.exe"]).flat_map(targets) {
        swap::sweep_target(&t, true);
    }
}

/// Up to 1.0 WinRust updated itself from the internet: an hourly SYSTEM task, a window, a download helper, a notification
/// with its own address scheme. All of that goes; a part that is not there is no error.
fn remove_updater() {
    const TASK: &str = "WinRust-update";
    let _ = task::stop(TASK); // fails when it is not running; `delete` alone would leave it running
    let _ = task::delete(TASK);
    soft("WinRust Updater", owned::remove_file(&start_lnk("WinRust Updater")));
    for exe in ["WinRust Updater.exe", "winrust-dev-dl.exe"] {
        for f in swap::target_files(&home().join(exe)) {
            soft(exe, owned::remove_file(&f));
        }
    }
    for f in ["dev-build.txt", "plugins.txt", "plugins-build.txt", "pending-stable.txt", "notified.txt"] {
        let _ = owned::remove_file(&home().join(f));
    }
    for e in fs::read_dir(home()).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name == "update" || swap::is_staging_dir(&name) {
            let _ = fs::remove_dir_all(e.path());
        }
    }
    let shared = program_data().join("WinRust");
    for f in ["update-state.txt", "dev-update-state.txt", "dev-install-progress.txt"] {
        let _ = owned::remove_file(&shared.join(f));
    }
    for value in ["AutoUpdate", "AutoUpdateNotifyOnly", "UpdateChannel", "DevAutoUpdate", "DevAutoUpdateNotifyOnly", "DevWaitBaseline"] {
        i18n::reg::delete_value(ARP, value);
    }
    let sid = init().ok().map(|s| s.sid.clone());
    for key in [r"HKCU\Software\Classes\AppUserModelId\WinRust.Updater", r"HKCU\Software\Classes\winrust-update"] {
        for key in [Some(key.to_string()), sid.as_deref().map(|sid| i18n::reg::for_user(key, sid))].into_iter().flatten() {
            if i18n::reg::exists(&key, None) {
                soft(&key, reg_del_tree(&key));
            }
        }
    }
}
