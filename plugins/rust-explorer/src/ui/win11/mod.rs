//! The folder window as Windows 11 lays it out, for the two Windows 11 styles: the tabs stand in the title bar, below them the
//! address row with a search box of its own, then the command bar; single-line rows, no column lines. The other styles keep
//! the compact layout of `ui::layout`. The colours are derived from the style's palette, so the user's own ones work too.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;

mod caption;
mod layout;
mod paint;
mod status;

pub(crate) use caption::{caption_at, message, reframe, strip_width};
pub(crate) use layout::{clear_rect, forget_widths, height, place};
use layout::wide;
pub(crate) use paint::{chevron_above, paint_strip};
pub(super) use paint::paint_rows;
pub(crate) use status::{click as status_click, paint as paint_status_views};

pub(crate) const STRIP_H: i32 = 40; // the tabs, in the title bar

/// The window is laid out as in Windows 11.
#[cfg(not(test))]
pub(crate) fn on() -> bool { winrust_common::style::style().is_win11() }

#[cfg(test)]
thread_local! { pub(crate) static TEST_ON: Cell<bool> = const { Cell::new(false) }; } // the tests of the other layout run on any machine
#[cfg(test)]
pub(crate) fn on() -> bool { TEST_ON.get() }

fn light() -> bool { winrust_common::style::style().light() }

/// The address row and the tab that is open: one step above the title bar.
pub(crate) fn layer() -> u32 {
    if own_bg() { mix(pal().bg, pal().text, 0.05) } else if light() { mix(pal().bg, 0x00FF_FFFF, 0.55) } else { mix(pal().bg, pal().text, 0.055) }
}

/// The address and search boxes.
pub(crate) fn field() -> u32 {
    if light() && !own_bg() { 0x00FF_FFFF } else { mix(layer(), pal().text, 0.055) }
}

/// The outline of such a box.
fn outline() -> u32 { mix(layer(), pal().text, if light() { 0.10 } else { 0.09 }) }

/// What lies under the pointer, on `base`.
pub(crate) fn over(base: u32) -> u32 { mix(base, pal().text, if light() { 0.045 } else { 0.075 }) }

/// A list row or tile: grey on dark, a pale accent on light, without a marker, as Explorer selects.
pub(crate) fn card_bg(sel: bool, hot: bool, focus: bool) -> u32 {
    let base = listbg();
    match (sel, focus) {
        (true, true) if light() => mix(base, pal().accent, if hot { 0.24 } else { 0.18 }),
        (true, true) => mix(base, pal().text, if hot { 0.27 } else { 0.22 }),
        (true, false) => mix(base, pal().text, 0.13),
        _ if hot && light() => mix(base, pal().accent, 0.08),
        _ if hot => mix(base, pal().text, 0.10),
        _ => base,
    }
}

/// Rows and gaps of the folder window, `compact` = "Decrease space between items".
pub(crate) fn spacing(compact: bool) -> compact::Spacing {
    let base = compact::metrics(compact);
    let row = if compact { 24 } else { 32 };
    compact::Spacing { details_row_h: row, card_top: 1, card_bottom: 1, nav_row: row, nav_drive: row, nav_head: 0, ..base }
}

const NAV_GAP: i32 = 13; // around a line between two groups of the left pane

/// Room for a group line above and below a row of the left pane: Home and This PC stand apart, as in Explorer.
pub(crate) fn nav_gaps(it: &NavItem) -> (i32, i32) {
    if !on() { return (0, 0); }
    if crate::is_home(&it.path) { (0, NAV_GAP) } else if this_pc(&it.path) { (NAV_GAP, 0) } else { (0, 0) }
}

/// What the command bar can do now. Asked for on every paint, so it costs one message and one clipboard question.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct Can { pub(crate) new: bool, pub(crate) paste: bool, pub(crate) change: bool, pub(crate) take: bool }

impl Can {
    pub(crate) fn now() -> Self {
        let Some((list, dir)) = ST.with(|c| c.try_borrow().ok().map(|s| (s.list, s.dir.clone()))) else { return Self::default() };
        let picked = !list.is_null() && unsafe { SendMessageW(list, LVM_GETSELECTEDCOUNT, 0, 0) } > 0;
        let drives = this_pc(&dir) && !searching();
        Self {
            new: can_create(&dir),
            paste: !no_folder(&dir) && crate::sh::can_paste(),
            change: picked && crate::can_rename(&dir),
            take: picked && !drives,
        }
    }
    pub(crate) fn key(self, k: i32) -> bool {
        match k - CMD {
            0 | 3 | 4 => self.change, // cut, rename, delete
            1 => self.take,
            2 => self.paste,
            _ => match k { NEW => self.new, SHARE => self.take, _ => true },
        }
    }
}

thread_local! { static SHOWN: Cell<Can> = Cell::new(Can::default()); }

/// The selection or the clipboard changed: the command bar is painted again when a button comes to life or goes grey.
pub(crate) fn commands_dirty() {
    if !on() || SHOWN.get() == Can::now() { return; }
    let bar = ST.with(|c| c.try_borrow().map_or(ptr::null_mut(), |s| s.tab));
    if !bar.is_null() { unsafe { InvalidateRect(bar, ptr::null(), 0); } }
}

/// The Share button: Windows' own share sheet, or a menu when there is more to choose from.
pub(crate) fn share(h: HWND) {
    let (_, _, paths) = crate::selected();
    if paths.is_empty() { return; }
    unsafe {
        let m = CreatePopupMenu();
        let entries = crate::share::append(m, &paths);
        let id = crate::menu::track_at(h, m, anchor(|l| l.share));
        if id > 0 { crate::share::execute(h, id as u32, &entries, &paths); }
    }
}

/// Screen point under a button of the command bar: where its menu opens.
pub(crate) fn anchor(button: fn(&Layout) -> RECT) -> Option<POINT> {
    let (chrome, n) = ST.with_borrow(|st| (st.tab, st.tabs.len()));
    if chrome.is_null() { return None; }
    unsafe {
        let mut cr: RECT = std::mem::zeroed();
        GetClientRect(chrome, &mut cr);
        let r = button(&super::layout(cr.right, n));
        let mut at = POINT { x: r.left, y: r.bottom + sc(4) };
        ClientToScreen(chrome, &mut at);
        (r.right > r.left).then_some(at)
    }
}

pub(crate) fn sort_label() -> &'static str { tr!("rust_explorer.sort_button") }
pub(crate) fn side_label() -> &'static str { tr!("rust_explorer.details_button") }

#[cfg(test)]
mod tests;
