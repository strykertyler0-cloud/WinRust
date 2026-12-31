//! The two buttons at the right end of the status line: the list with its columns, or large pictures.
use super::*;

const W: i32 = 30;

/// The buttons in a client area of `cw` x `ch`: details, large icons.
fn boxes(cw: i32, ch: i32) -> [RECT; 2] {
    let (t, b) = (ch - sc(STATUS_H) + sc(2), ch - sc(2));
    let right = cw - sc(10);
    [rc(right - 2 * sc(W), t, right - sc(W), b), rc(right - sc(W), t, right, b)]
}

/// Which view is on: 0 the details, 1 the large icons.
fn shown() -> Option<usize> {
    match crate::viewmode::current_view() { (false, _) => Some(0), (true, 81..=191) => Some(1), _ => None }
}

/// Paints them; the left end of the space they take.
pub(crate) unsafe fn paint(dc: HDC, cw: i32, ch: i32) -> i32 {
    let ground = listbg();
    let boxes = boxes(cw, ch);
    let old = SelectObject(dc, kept_font(14, 400, winrust_common::style::icon_face()) as HGDIOBJ);
    for (i, (r, glyph)) in boxes.iter().zip(["\u{E8FD}", "\u{E80A}"]).enumerate() {
        let on = shown() == Some(i);
        if on {
            fill(dc, *r, mix(ground, pal().text, 0.28), sc(4));
            fill(dc, rc(r.left + 1, r.top + 1, r.right - 1, r.bottom - 1), over(ground), sc(3));
        }
        text(dc, glyph, *r, if on { pal().text } else { pal().dim }, DT_CENTER);
    }
    SelectObject(dc, old);
    boxes[0].left
}

/// A press at (x, y) of the main window: true when it was on one of them.
pub(crate) unsafe fn click(h: HWND, x: i32, y: i32) -> bool {
    if !on() { return false; }
    let mut cr: RECT = std::mem::zeroed();
    GetClientRect(h, &mut cr);
    let Some(i) = boxes(cr.right, cr.bottom).iter().position(|r| inside(r, x, y)) else { return false };
    if shown() != Some(i) { crate::viewmode::pick(h, if i == 0 { crate::viewmode::DETAILS } else { crate::viewmode::FIRST + 1 }); }
    status_dirty(h);
    true
}
