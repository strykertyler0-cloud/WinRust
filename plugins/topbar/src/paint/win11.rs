//! The taskbar as Windows 11 draws it: flat plates under the buttons, a short mark under running apps, the clock set
//! flush right in the regular weight with the bell beside it, and a sliver at the corner that shows the desktop.
use super::*;

/// The horizontal bar of the two Windows 11 styles. A side bar, which Windows 11 has none of, keeps WinRust's own look.
pub(crate) fn win11() -> bool { style().is_win11() && !vert() }

/// The settings that start out differently there: no Search (Start and Win+S search), Task View or input-language button, no
/// gear (the bar's own menu opens the settings), Start before Search, no line before the tray, the battery without its
/// percentage.
pub(crate) fn follows_style(o: Opt) -> bool {
    matches!(o, Opt::NoSearch | Opt::NoTaskView | Opt::NoLang | Opt::NoGear | Opt::StartFirst | Opt::NoTrayLine | Opt::NoBatteryPct)
}

/// What `opt_vals` holds for such a setting while its file is missing: it then follows the style.
pub(crate) const UNSET: u32 = u32::MAX;

/// The value of a setting nobody has chosen.
pub(crate) fn unset_value() -> u32 { u32::from(style().is_win11()) }

/// Room for the bell right of the time, logical px.
pub(crate) const BELL_W: i32 = 26;

/// The plate under a button: `hover` and `active` go from 0 to 1.
pub(crate) fn plate(hover: f32, active: f32) -> u32 {
    let bg = pal().bg;
    // light: whiter than the bar, dark: a veil of the text colour
    let (to, h, a) = if style().light() { (0x00FF_FFFF, 0.62, 0.85) } else { (pal().text, 0.075, 0.105) };
    mix(bg, to, (h * hover).max(a * active + 0.03 * hover * active))
}

/// A button's plate, with the edge of a second one behind it when several windows share the button.
pub(crate) unsafe fn paint_plate(dc: HDC, r: RECT, hover: f32, active: f32, press: f32, windows: usize) {
    let rad = sc(8);
    let face = mix(plate(hover, active), pal().bg, 0.35 * press);
    let front = if windows > 1 {
        fill(dc, r, mix(pal().bg, plate(1.0, 0.0), hover.max(active)), rad);
        let front = RECT { right: r.right - sc(3), ..r };
        fill(dc, RECT { right: front.right + 1, ..front }, pal().bg, rad);
        front
    } else { r };
    if active > 0.01 && style().light() {
        fill(dc, front, mix(pal().bg, pal().text, 0.08 * active), rad); // a fine outline
        fill(dc, RECT { left: front.left + 1, top: front.top + 1, right: front.right - 1, bottom: front.bottom - 1 }, face, rad - 2);
    } else {
        fill(dc, front, face, rad);
    }
}

/// The length of the mark under a running app: a dash, longer in the accent colour under the window in front.
pub(crate) fn mark_w(active: f32) -> i32 { sc(6) + (sc(10) as f32 * active).round() as i32 }

pub(crate) fn mark_color(lit: bool) -> u32 { if lit { pal().accent } else { mix(pal().bg, pal().text, 0.55) } }

/// Two lines set flush right and the bell. The whole cell opens the calendar with the notifications.
pub(crate) unsafe fn clock(dc: HDC, cell: RECT, (first, second): (String, String), f_small: HFONT, f_glyph: HFONT) {
    let bell = RECT { left: cell.right - sc(BELL_W), ..cell };
    let lines = RECT { left: cell.left + sc(4), right: bell.left - sc(4), ..cell };
    let mid = (cell.top + cell.bottom) / 2;
    let old = SelectObject(dc, f_small);
    if second.is_empty() {
        text(dc, &first, lines, pal().text, DT_RIGHT);
    } else {
        text(dc, &first, RECT { top: mid - sc(17), bottom: mid, ..lines }, pal().text, DT_RIGHT);
        text(dc, &second, RECT { top: mid, bottom: mid + sc(16), ..lines }, pal().text, DT_RIGHT);
    }
    SelectObject(dc, f_glyph);
    text(dc, "\u{EA8F}", bell, pal().text, DT_CENTER);
    SelectObject(dc, old);
}

/// The corner that shows the desktop: nothing at rest, a fine line under the pointer.
pub(crate) unsafe fn paint_corner(dc: HDC, r: RECT, hover: f32) {
    if hover < 0.01 { return; }
    let (x, mid) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    fill(dc, RECT { left: x, top: mid - sc(8), right: x + sc(1).max(1), bottom: mid + sc(8) }, mix(pal().bg, pal().text, 0.6 * hover), 0);
}
