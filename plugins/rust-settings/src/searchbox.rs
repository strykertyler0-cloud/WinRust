//! rust-settings: the search in the title bar and the list of what it found, which hangs below it.

use super::*;
use std::cell::RefCell;

pub(super) const NAV_SEARCH: i32 = 102;
const WIDTH: i32 = 516;
const ROW: i32 = 48;
const MOST: usize = 8;

thread_local! {
    /// What answers the text typed so far.
    static HITS: RefCell<Vec<find::Hit>> = const { RefCell::new(Vec::new()) };
}

/// The field in the title bar (device px).
pub(super) fn field(cw: i32, dpi: i32) -> RECT {
    let p = |v: i32| v * dpi / 96;
    let w = p(WIDTH).min(cw - 2 * p(158)).max(p(160));
    let left = (cw - w) / 2;
    RECT { left, top: p(8), right: left + w, bottom: p(40) }
}

/// The text inside `field`.
pub(super) fn edit_rect(cw: i32, dpi: i32) -> RECT {
    let (r, p) = (field(cw, dpi), |v: i32| v * dpi / 96);
    RECT { left: r.left + p(40), top: r.top + p(7), right: r.right - p(14), bottom: r.bottom - p(6) }
}

/// The list is open: something was typed.
pub(super) fn listing(a: &App) -> bool { !a.nav_query.trim().is_empty() }

fn popup(cw: i32, dpi: i32, n: usize) -> RECT {
    let (r, p) = (field(cw, dpi), |v: i32| v * dpi / 96);
    RECT { top: r.bottom + p(4), bottom: r.bottom + p(4 + 8 + ROW * n.max(1) as i32), ..r }
}

fn line(cw: i32, dpi: i32, n: usize, i: usize) -> RECT {
    let (r, p) = (popup(cw, dpi, n), |v: i32| v * dpi / 96);
    RECT { left: r.left + p(4), top: r.top + p(4 + ROW * i as i32), right: r.right - p(4), bottom: r.top + p(4 + ROW * (i as i32 + 1)) }
}

/// What a click at (x, y) (device px) does here; None when it is elsewhere.
pub(super) fn at(a: &App, cw: i32, x: i32, y: i32) -> Option<Act> {
    let within = |r: RECT| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
    if within(field(cw, a.dpi)) { return Some(Act::Search); }
    if !listing(a) { return None; }
    let n = HITS.with_borrow(Vec::len);
    if !within(popup(cw, a.dpi, n)) { return None; }
    Some((0..n).find(|&i| within(line(cw, a.dpi, n, i))).map_or(Act::Search, Act::Found))
}

/// The text in the field changed.
pub(super) unsafe fn typed(hwnd: HWND, text: String) {
    if text.trim().is_empty() {
        HITS.with_borrow_mut(Vec::clear);
    } else {
        let hits = APP.with_borrow(|a| find::hits_with(&a.pages, &text, page_visible));
        HITS.set(hits.into_iter().take(MOST).collect());
    }
    APP.with_borrow_mut(|a| (a.nav_query, a.hit) = (text, Some(0)));
    unsafe { InvalidateRect(hwnd, null(), 0) };
}

/// Opens line `i` of the list; a row the search found is scrolled to and marked.
pub(super) unsafe fn open(hwnd: HWND, i: usize) {
    let hit = HITS.with_borrow_mut(|h| (i < h.len()).then(|| h.swap_remove(i)));
    unsafe {
        close(hwnd);
        if let Some(hit) = hit { find::open(hwnd, hit); }
    }
}

/// Keys of the field: Up and Down pick a line, Enter opens it; Enter and Esc end the search.
pub(super) unsafe fn key(hwnd: HWND, k: VIRTUAL_KEY) {
    let n = HITS.with_borrow(Vec::len);
    unsafe {
        match k {
            VK_UP | VK_DOWN if n > 0 => {
                APP.with_borrow_mut(|a| {
                    let at = a.hit.unwrap_or(0).min(n - 1);
                    a.hit = Some(if k == VK_UP { (at + n - 1) % n } else { (at + 1) % n });
                });
                InvalidateRect(hwnd, null(), 0);
            }
            VK_UP | VK_DOWN => {}
            VK_RETURN if n > 0 => open(hwnd, APP.with_borrow(|a| a.hit.unwrap_or(0)).min(n - 1)),
            VK_RETURN => {}
            _ => close(hwnd),
        }
    }
}

/// Puts the cursor in the field.
pub(super) unsafe fn focus(hwnd: HWND) {
    unsafe {
        let mut ed = GetDlgItem(hwnd, NAV_SEARCH);
        if ed.is_null() {
            let (dpi, font) = APP.with_borrow(|a| (a.dpi, a.fonts[0]));
            topbar_opts::views::refresh_index();
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let e = edit_rect(rc.right, dpi);
            ed = CreateWindowExW(0, wide("EDIT").as_ptr(), null(), WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32, e.left, e.top, e.right - e.left, e.bottom - e.top, hwnd, NAV_SEARCH as HMENU, GetModuleHandleW(null()), null());
            if ed.is_null() {
                return;
            }
            SendMessageW(ed, WM_SETFONT, font as usize, 0);
            SendMessageW(ed, EM_LIMITTEXT, 100, 0);
            EDIT_PROC.store(SetWindowLongPtrW(ed, GWLP_WNDPROC, edit_proc as *const () as isize), std::sync::atomic::Ordering::Relaxed);
        }
        SetFocus(ed);
        SendMessageW(ed, EM_SETSEL, 0, -1);
        InvalidateRect(hwnd, null(), 0);
    }
}

/// Empties the search and takes its field and its list away.
pub(super) unsafe fn close(hwnd: HWND) {
    unsafe {
        let ed = GetDlgItem(hwnd, NAV_SEARCH);
        if ed.is_null() { return; }
        if GetFocus() == ed {
            SetFocus(hwnd);
        }
        DestroyWindow(ed);
        HITS.with_borrow_mut(Vec::clear);
        APP.with_borrow_mut(|a| {
            a.nav_query.clear();
            a.hit = None;
        });
        InvalidateRect(hwnd, null(), 0);
    }
}

/// The solid colour of a field that has an edit control in it.
pub(super) fn ground(t: &Theme) -> u32 { mix(t.bg, t.fg, if t.light { 0.0 } else { 0.05 }) }

/// A field with a magnifier; `lit`: the cursor is in it.
pub(super) unsafe fn pill(mem: HDC, ink: &mut Ink, a: &App, t: &Theme, r: RECT, lit: bool, d: i32) {
    let p = |v: i32| v * a.dpi / 96;
    unsafe {
        glass::with_canvas(mem, |g| {
            if lit {
                // the accent line along the lower edge
                glass::fill_rounded_on(g, r, t.accent, 1.0, d);
                glass::fill_rounded_on(g, RECT { bottom: r.bottom - p(2), ..r }, ground(t), 1.0, d);
            } else {
                glass::fill_rounded_on(g, r, ground(t), 1.0, d);
            }
            glass::outline(g, RECT { bottom: if lit { r.bottom - p(2) } else { r.bottom }, ..r }, t.fg, 0.08, 1.0, d);
        });
    }
    ink.icon(16.0, "\u{E721}", RECT { left: r.left + p(8), right: r.left + p(32), ..r }, t.fg, DT_CENTER);
}

pub(super) unsafe fn paint(mem: HDC, a: &App, t: &Theme, cw: i32, typing: bool, ink: &mut Ink) {
    let r = field(cw, a.dpi);
    unsafe { pill(mem, ink, a, t, r, typing, if t.square { 0 } else { r.bottom - r.top }) };
    if !typing {
        ink.body(BODY, tr!("rust_settings.find_a_setting"), edit_rect(cw, a.dpi), t.dim, DT_LEFT);
    }
}

/// Where a result is: its page with the ones above it, and the section.
fn path(hit: &find::Hit) -> String {
    let mut parts: Vec<&str> = titlebar::chain(hit.page).into_iter().map(title_of).collect();
    if hit.name.is_empty() { parts.pop(); }
    parts.extend([hit.card.as_str(), hit.section.as_str()].into_iter().filter(|s| !s.is_empty()));
    parts.join(" \u{203A} ")
}

/// The list below the field, over everything else.
pub(super) unsafe fn paint_list(mem: HDC, a: &App, t: &Theme, cw: i32) {
    if !listing(a) { return; }
    let p = |v: i32| v * a.dpi / 96;
    let rd = |v: i32| if t.square { 0 } else { p(v) };
    HITS.with_borrow(|hits| unsafe {
        let r = popup(cw, a.dpi, hits.len());
        glass::float(mem, r, t, rd(16), a.dpi);
        let mut ink = Ink::new(r, 1.0);
        if hits.is_empty() {
            ink.body(BODY, &trf!("rust_settings.no_results", a.nav_query.trim()), RECT { left: r.left + p(16), right: r.right - p(16), ..r }, t.dim, DT_LEFT);
        }
        for (i, hit) in hits.iter().enumerate() {
            let l = line(cw, a.dpi, hits.len(), i);
            if a.hit == Some(i) {
                glass::with_canvas(mem, |g| glass::fill_rounded_on(g, l, t.fg, 0.07, rd(8)));
            }
            ink.icon(16.0, tree::NODES[hit.page].glyph, RECT { left: l.left + p(8), right: l.left + p(32), ..l }, t.fg, DT_CENTER);
            let name = if hit.name.is_empty() { title_of(hit.page) } else { hit.name.as_str() };
            let above = path(hit);
            let text = RECT { left: l.left + p(44), right: l.right - p(12), ..l };
            row_label(&mut ink, name, Some(&above), l, text, t.fg, t.dim, &p);
        }
        ink.flush(mem, r, a);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_field_stays_between_the_name_and_the_caption_buttons() {
        for dpi in [96, 120, 144, 192] {
            for w in [760, 1000, 1200, 2560] {
                let cw = w * dpi / 96;
                let r = field(cw, dpi);
                assert!(r.left >= 130 * dpi / 96 && r.right <= cw - (chrome::BTN_W * 3 + 10) * dpi / 96, "{w} at {dpi}");
                let e = edit_rect(cw, dpi);
                assert!(e.left > r.left && e.right < r.right && e.top > r.top && e.bottom < r.bottom);
            }
        }
    }

    #[test]
    fn a_click_on_a_line_of_the_list_opens_that_line() {
        let a = App { dpi: 96, nav_query: "x".into(), ..App::default() };
        let hit = |page| find::Hit { page, card: String::new(), section: String::new(), name: String::new() };
        HITS.set(vec![hit(0), hit(1)]);
        let l = line(1200, 96, 2, 1);
        assert!(matches!(at(&a, 1200, l.left + 5, l.top + 5), Some(Act::Found(1))));
        assert!(at(&a, 1200, l.left + 5, l.bottom + 40).is_none());
        assert_eq!(path(&hit(0)), title_of(SYSTEM_PAGE));
        HITS.set(Vec::new());
    }
}
