//! One window for every start: a second one hands its page (and what to look for on the Apps page) to the window that is open.

use super::*;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;

const REOPEN: u32 = WM_APP + 0x513;
const COPY_APP_SEARCH: usize = 0x5752_4150;
/// A window with this property knows the messages above and the page numbers of this version.
const PROP: &str = "WinRust.Settings.Pages.v3";

pub(crate) unsafe fn register(hwnd: HWND) {
    unsafe { SetPropW(hwnd, wide(PROP).as_ptr(), 1isize as _); }
}

/// Brings the window `old` to the front, on `page`. False: it is of another version and cannot go there.
/// Page links carry a number, never an address in another process.
pub(crate) unsafe fn reuse(old: HWND, page: Option<usize>, app_query: Option<&str>, find_bt: bool) -> bool {
    unsafe {
        let ours = !GetPropW(old, wide(PROP).as_ptr()).is_null();
        if !ours && page.is_some() { return false; }
        if IsIconic(old) != 0 { ShowWindowAsync(old, SW_RESTORE); }
        let popup = GetLastActivePopup(old);
        winrust_common::fg::force(popup);
        if !ours || popup != old || IsWindowEnabled(old) == 0 { return true; }
        if let Some(q) = app_query.filter(|q| page == Some(APPS_PAGE) && !q.is_empty() && q.len() <= 1024) {
            let cds = COPYDATASTRUCT { dwData: COPY_APP_SEARCH, cbData: q.len() as u32, lpData: q.as_ptr() as *mut _ };
            let mut res = 0usize;
            if SendMessageTimeoutW(old, WM_COPYDATA, 0, (&raw const cds) as LPARAM, SMTO_ABORTIFHUNG | SMTO_NORMAL, 1000, &mut res) != 0 && res != 0 {
                return true;
            }
        }
        PostMessageW(old, REOPEN, page.map_or(0, |p| p + 1), find_bt as LPARAM);
        true
    }
}

/// Nothing waits for an answer that leaving the page would throw away.
fn free() -> bool {
    APP.with_borrow(|a| a.pending == 0 && a.prompt.is_none() && a.drag.is_none() && a.arr.is_none())
}

/// The messages of `reuse`; None leaves the message to the window procedure.
pub(crate) unsafe fn message(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    unsafe {
        match msg {
            REOPEN => {
                if let Some(page) = wp.checked_sub(1).filter(|&p| p < PAGES && free()) {
                    searchbox::close(hwnd);
                    if APP.with_borrow(|a| a.page != page) || (page == BT_PAGE && lp == 0 && bt::picker_open()) {
                        open_page(hwnd, page);
                    }
                    if page == BT_PAGE && lp == 1 { find_bluetooth(); }
                }
                Some(0)
            }
            WM_COPYDATA if lp != 0 => {
                let cds = std::ptr::read_unaligned(lp as *const COPYDATASTRUCT);
                if cds.dwData != COPY_APP_SEARCH { return None; }
                if cds.lpData.is_null() || cds.cbData == 0 || cds.cbData > 1024 || !free() { return Some(0); }
                let bytes = std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize);
                let Some(q) = std::str::from_utf8(bytes).ok().map(normalize_app_query).filter(|s| !s.is_empty()) else { return Some(0) };
                searchbox::close(hwnd);
                if APP.with_borrow(|a| a.page != APPS_PAGE) {
                    open_page(hwnd, APPS_PAGE);
                } else {
                    APP.with_borrow_mut(|a| a.apps = None);
                    ext::read_programs(ping);
                }
                apply_app_query(hwnd, &q);
                Some(1)
            }
            WM_DESTROY => {
                RemovePropW(hwnd, wide(PROP).as_ptr());
                None
            }
            _ => None,
        }
    }
}
