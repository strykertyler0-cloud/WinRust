//! rtaskmgr-win32: replaces Task Manager through an IFEO Debugger; ships rs-du (disk cleaner) and debloat (optional Speed page actions, not run automatically) next to it.
use crate::*;

pub(crate) const TM_KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe";

/// Another replacement's Debugger (Process Explorer's "Replace Task Manager" writes the same value), saved once, put back on uninstall.
pub(crate) const TM_STATE: &str = r"HKLM\SOFTWARE\plugin-launcher\rtaskmgr-win32";

/// Ours only: a Debugger set by another program is not this plugin.
pub(crate) fn tm_installed() -> bool {
    reg_str(TM_KEY, "Debugger").is_some_and(|d| d.to_lowercase().contains("rtaskmgr"))
}

pub(crate) fn tm_dir() -> PathBuf {
    program_files().join("rtaskmgr")
}

pub(crate) fn tm_leftovers() -> bool {
    let dir = tm_dir();
    let owned_left = super::owned::plain_dir(&dir) == Ok(true)
        && ["rtaskmgr-win32.exe", "debloat.exe"].iter().any(|n| !crate::update::target_files(&dir.join(n)).is_empty());
    owned_left
        || i18n::reg::exists(TM_STATE, None)
        || crate::task::launches("rtaskmgr", &dir.join("rtaskmgr-win32.exe"))
        || start_lnk("Task manager").is_file()
}

// Image File Execution Options "Debugger": Windows starts our exe instead of taskmgr.exe (the system file stays untouched, so this is fully reversible).
pub(crate) fn tm_install() -> Result<(), String> {
    if let Some(old) = i18n::reg::get_text(TM_KEY, "Debugger").filter(|_| !tm_installed() && reg_str(TM_STATE, "Debugger").is_none()) {
        reg_add_str(TM_STATE, "Debugger", &old)?;
    }
    with_payload(&["Task manager.exe", "rs-du.exe", "debloat.exe"], |d| {
        let dst = tm_dir().join("rtaskmgr-win32.exe");
        let _ = run("taskkill", &["/f", "/im", "rtaskmgr-win32.exe"]); // an update: a running exe cannot be overwritten
        fs::create_dir_all(tm_dir()).map_err(|e| e.to_string())?;
        put(&d.join("Task manager.exe"), &dst)?;
        put(&d.join("rs-du.exe"), &tm_dir().join("rs-du.exe"))?;
        put(&d.join("debloat.exe"), &tm_dir().join("debloat.exe"))?; // the Speed page's optional groups (updaters, Defender, NTFS, hosts)
        // the search (and the bar's Start panel) lists Start Menu shortcuts only, so without one the task manager is invisible to them
        soft(tr!("installer.start_menu_shortcut_was_not_created_sear"), shortcut(&start_lnk("Task manager"), &dst, ""));
        // elevated start without a UAC prompt (the exe re-launches itself through this task), so it can end protected processes
        soft(tr!("installer.rtaskmgr_task_was_not_created_launching"), user_task("rtaskmgr", &dst, "", true, crate::task::When::OnDemand));
        reg_add_str(TM_KEY, "Debugger", &format!("\"{}\"", dst.display()))
    })
}

pub(crate) fn tm_uninstall() -> Result<(), String> {
    // first what the Speed page switched on (profile, shell blocks, debloat groups): it needs the exe and debloat.exe next to it.
    // On failure everything stays, so uninstalling again retries.
    let exe = tm_dir().join("rtaskmgr-win32.exe");
    if exe.is_file() {
        let _ = run("taskkill", &["/f", "/im", "rtaskmgr-win32.exe"]);
        let undo = || out(&exe.display().to_string(), &["--undo-speed"]);
        if let Err(first) = undo() {
            // a copy that cannot start would block its own removal for ever: this installer's copy takes its place and tries once more
            with_payload(&["Task manager.exe"], |d| put(&d.join("Task manager.exe"), &exe)).map_err(|e| format!("{first} ({e})"))?;
            undo()?;
        }
    }
    // registry before removing files, shortcut, or task: if IFEO delete/restore is denied, rtaskmgr stays intact and retryable.
    // Only our value: the key may hold other IFEO settings (e.g. mitigation policies) that are not ours to remove. The replacement found at install comes back.
    match i18n::reg::get_text(TM_STATE, "Debugger") {
        Some(old) => reg_add_str(TM_KEY, "Debugger", &old)?,
        None if tm_installed() => reg_del_val(TM_KEY, "Debugger")?,
        None => {}
    }
    soft(TM_STATE, reg_del_tree(TM_STATE));
    soft("Task manager", super::owned::remove_file(&start_lnk("Task manager")));
    let _ = crate::task::stop("rtaskmgr");
    let _ = crate::task::delete("rtaskmgr");
    let dir = tm_dir();
    let debloat = dir.join("debloat.exe");
    i18n::proc::kill_exe(&exe);
    i18n::proc::kill_exe(&debloat);
    let mut files = Vec::new();
    if super::owned::plain_dir(&dir)? {
        files.extend(crate::update::target_files(&debloat));
        files.extend(crate::update::target_files(&exe));
    }
    let removed = super::owned::remove(&dir, &files);
    cleaner_release(bar_dir().join("topbar.exe").is_file());
    removed
}

/// The drives with files in the disk cleaner's quarantine: it keeps a non-empty list for each drive next to its exe.
fn quarantined() -> Vec<char> {
    ('A'..='Z').filter(|d| fs::metadata(tm_dir().join(format!("quarantine-{d}.tsv"))).is_ok_and(|m| m.len() > 0)).collect()
}

/// rs-du (disk cleaner) lives in the task manager folder and is shared by rtaskmgr-win32 and the topbar menu:
/// it goes away only when the other plugin is gone too, and stays while files are in its quarantine: nothing else can bring
/// them back or free their space.
pub(crate) fn cleaner_release(other_installed: bool) {
    let exe = tm_dir().join("rs-du.exe");
    let held = quarantined();
    if !other_installed && held.is_empty() {
        i18n::proc::kill_exe(&exe);
        let dir = tm_dir();
        if super::owned::plain_dir(&dir) == Ok(true) {
            for f in crate::update::target_files(&exe) {
                soft("rs-du.exe", super::owned::remove_file(&f));
            }
        }
    } else if !other_installed {
        let exe = exe.display();
        for d in held {
            WARN.lock().unwrap().push(trf!("installer.files_are_left_in_the_disk_cleaner_s_qua", d = d, exe = exe));
        }
    }
    let _ = fs::remove_dir(tm_dir()); // only succeeds when empty
}

#[cfg(test)]
mod tests {

}
