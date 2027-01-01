use crate::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub(crate) static LAST_HOTKEY_SIG: std::sync::Mutex<Option<([u32; 3], bool)>> = std::sync::Mutex::new(None);

/// Another program had the search key at the last try.
static OPEN_TAKEN: AtomicBool = AtomicBool::new(false);

pub(crate) fn launcher_hotkey_sig(table: &winrust_common::shortcuts::Table, bar: bool) -> ([u32; 3], bool) {
    use winrust_common::shortcuts::Action;
    ([table[Action::SearchOpen as usize].pack(), table[Action::SearchRun as usize].pack(), table[Action::SearchWinS as usize].pack()], bar)
}

/// (Re)registers the configurable hotkeys (winrust_common::shortcuts): 1 search, 2 Run, 4 search again. Win+key ones are
/// left to topbar's keyboard hook while it runs (it posts the same WM_HOTKEY).
/// Returns `None` when the relevant shortcuts and topbar state are unchanged (unless `force`), else `Some(search_open_ok)`.
/// Unchanged, a search key that another program had is tried again.
pub(crate) unsafe fn sync_hotkeys(h: HWND, force: bool) -> Option<bool> {
    use winrust_common::shortcuts::{self as sc, Action};
    let bar = !FindWindowW(wide("topbar").as_ptr(), null()).is_null();
    let table = sc::snapshot();
    let sig = launcher_hotkey_sig(&table, bar);
    {
        let mut last = LAST_HOTKEY_SIG.lock().unwrap();
        if !force && *last == Some(sig) {
            let s = table[Action::SearchOpen as usize];
            if OPEN_TAKEN.load(Relaxed) && RegisterHotKey(h, 1, s.mods | MOD_NOREPEAT, s.vk) != 0 {
                OPEN_TAKEN.store(false, Relaxed);
            }
            return None;
        }
        *last = Some(sig);
    }
    let mut ok = true;
    for (id, a) in [(1, Action::SearchOpen), (2, Action::SearchRun), (4, Action::SearchWinS)] {
        UnregisterHotKey(h, id);
        let s = table[a as usize];
        if s.is_none() || (id != 1 && bar && s.mods & sc::MOD_WIN != 0) {
            continue;
        }
        if RegisterHotKey(h, id, s.mods | MOD_NOREPEAT, s.vk) == 0 && id == 1 {
            ok = false;
        }
    }
    OPEN_TAKEN.store(!ok, Relaxed);
    Some(ok)
}

/// Says that another program has the search key, without holding up the caller.
pub(crate) fn warn_key_taken() {
    let key = winrust_common::shortcuts::get(winrust_common::shortcuts::Action::SearchOpen).display();
    std::thread::spawn(move || {
        let text = winrust_common::trf!("rust_search.shortcut_is_already_in_use", key);
        unsafe { MessageBoxW(null_mut(), wide(&text).as_ptr(), wide(launcher_title()).as_ptr(), MB_ICONERROR) };
    });
}

pub(crate) unsafe fn reload_hotkeys(h: HWND) {
    winrust_common::shortcuts::reload();
    if sync_hotkeys(h, false) == Some(false) {
        warn_key_taken();
    }
    InvalidateRect(h, null(), 0); // hints show configurable shortcuts, not just the global hotkeys
}
