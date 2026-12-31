//! What a new folder window needs before its first picture is prepared on another core, and what the picture does not show
//! is done after it.

use crate::*;
use std::{sync::Mutex, thread::JoinHandle};

static ICONS: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

/// Loads the shell's icon list while the UI thread begins with the window; Windows keeps it for the whole process.
/// (The fonts read ahead like this took 2.5 MB and saved no time.)
pub(crate) fn warm_up() {
    let work = std::thread::Builder::new().spawn(|| unsafe {
        use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        ui::warm_drive_icons();
        if com { CoUninitialize(); }
    });
    *ICONS.lock().unwrap_or_else(|e| e.into_inner()) = work.ok();
}

/// Before the UI thread asks the shell for an icon: while another thread still loads the list, the shell answers "none".
pub(crate) fn icons_ready() {
    let work = ICONS.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(work) = work { let _ = work.join(); }
}

/// The window is on screen: it takes dropped files and the shell learns which folder it shows.
pub(crate) fn finish(h: HWND) {
    let (list, glist, tab) = ST.with_borrow(|st| (st.main_list, st.glist, st.tab));
    for target in [list as isize, glist as isize, ui::nav_window()] {
        if target != 0 { let _ = sh::register_drop(target as _, h as isize); } // the left pane: drops onto its folders
    }
    let _ = sh::register_tab_drop(tab as _, h as isize); // files dropped onto a tab go to its folder
    let _ = sh::register_drop(h as _, h as isize); // OLE finds the parent through transparent list margins
    listing::announce(h);
}
