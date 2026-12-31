//! The tabs are the title bar: the free part of their row moves the window, the caption buttons stand at its right end.
//! `RxChrome` covers that row, so it lets those parts through to the main window, which answers for the frame.
use super::*;
use winrust_common::ui::{chrome as frame, tokens::surface};

const MIN: (i32, i32) = (360, 260); // the smallest window
/// Room kept free between the tabs and the caption buttons: something to drag the window by.
pub(super) const MIN_CAPTION: i32 = 40;

fn dpi() -> i32 { sc(96) }

/// What is left of the client width `cw` for the tabs.
pub(crate) fn strip_width(cw: i32) -> i32 {
    if on() { (frame::title_right(cw, dpi()) - sc(MIN_CAPTION)).max(0) } else { cw }
}

fn at(x: i32, y: i32, cw: i32, zoomed: bool) -> u32 {
    frame::edge(dpi(), x, y, cw, zoomed).unwrap_or(if y < sc(STRIP_H) { HTCAPTION } else { HTCLIENT })
}

/// True where the painted chrome is the window's frame: the caption buttons, the top edge and the row beside the tabs.
pub(crate) fn caption_at(l: &Layout, cw: i32, x: i32, y: i32, zoomed: bool) -> bool {
    if y >= sc(STRIP_H) { return false; }
    frame::edge(dpi(), x, y, cw, zoomed).is_some() || super::super::hit(l, x, y) == NONE
}

/// The main window's frame messages; None leaves the message to the window procedure.
pub(crate) unsafe fn message(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    if !matches!(m, WM_NCCALCSIZE | WM_NCHITTEST | WM_GETMINMAXINFO | WM_NCMOUSEMOVE | WM_NCMOUSELEAVE | WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK | WM_NCLBUTTONUP | WM_NCDESTROY | WM_CAPTURECHANGED | WM_CANCELMODE | WM_LBUTTONUP) || !on() { return None; }
    let before = frame::button_state(h);
    let done = frame::message(h, m, wp, lp, MIN, at);
    if frame::button_state(h) != before {
        let bar = ST.with(|c| c.try_borrow().map_or(ptr::null_mut(), |s| s.tab));
        let mut r: RECT = std::mem::zeroed();
        if !bar.is_null() && GetClientRect(bar, &mut r) != 0 {
            InvalidateRect(bar, &rc(frame::title_right(r.right, dpi()), 0, r.right, sc(STRIP_H)), 0);
        }
    }
    done
}

/// Windows measures the frame again: the title bar comes or goes with the style.
pub(crate) fn reframe(h: HWND) {
    unsafe { SetWindowPos(h, ptr::null_mut(), 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); }
}

/// Minimize, maximize and close, as Windows draws them.
pub(super) unsafe fn paint_buttons(dc: HDC, root: HWND, cw: i32) {
    let (hot, held) = frame::button_state(root);
    let zoomed = IsZoomed(root) != 0;
    SelectObject(dc, kept_font(10, 400, winrust_common::style::icon_face()) as HGDIOBJ);
    for (code, r) in frame::buttons(cw, dpi()) {
        let mut ink = pal().text;
        if hot == code {
            let k = if held == code { surface::CAPTION_PRESSED } else { 1.0 };
            let bg = if code == HTCLOSE { ink = surface::ON_CLOSE; mix(pal().bg, surface::CLOSE_HOVER, k) } else { mix(pal().bg, over(pal().bg), k) };
            fill_rect_solid(dc, &r, bg);
        }
        text(dc, frame::glyph(code, zoomed), r, ink, DT_CENTER);
    }
}
