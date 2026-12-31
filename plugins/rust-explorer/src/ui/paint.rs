#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use windows_sys::Win32::{UI::Input::KeyboardAndMouse::{GetFocus}};

// ---------- painting ----------

thread_local! {
    static DROP_CRUMB: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Highlights breadcrumb `seg` as the active OLE drag-and-drop target (or clears when `None`).
pub fn set_drop_crumb(chrome: HWND, seg: Option<usize>) {
    if DROP_CRUMB.replace(seg) != seg && !chrome.is_null() {
        unsafe { InvalidateRect(chrome, ptr::null(), 0); }
    }
}

pub(super) fn drop_crumb() -> Option<usize> { DROP_CRUMB.get() }

/// GDI+ for anti-aliased rounded shapes (started once in main); fill() falls back to plain GDI without it.
pub fn gdiplus_start() {
    use windows_sys::Win32::Graphics::GdiPlus::{GdiplusStartup, GdiplusStartupInput};
    unsafe {
        let (mut tok, mut inp): (usize, GdiplusStartupInput) = (0, std::mem::zeroed());
        inp.GdiplusVersion = 1;
        GdiplusStartup(&mut tok, &inp, ptr::null_mut());
    }
}

/// Fills `r` (right / bottom exclusive) in `c`; `rad` > 0 rounds the corners (rad = corner diameter), anti-aliased.
pub(crate) unsafe fn fill(dc: HDC, r: RECT, c: u32, rad: i32) {
    fill_flat(dc, r, c, rad);
    winrust_common::style::finish(dc, r, c, rad);
}

/// Fast flat rectangle fill using the stock DC_BRUSH (no CreateSolidBrush / DeleteObject churn).
pub(crate) unsafe fn fill_rect_solid(dc: HDC, r: &RECT, c: u32) {
    let prev = SetDCBrushColor(dc, c);
    FillRect(dc, r, GetStockObject(DC_BRUSH) as HBRUSH);
    SetDCBrushColor(dc, prev);
}

unsafe fn fill_flat(dc: HDC, r: RECT, c: u32, rad: i32) {
    let rad = if winrust_common::style::style().square() { 0 } else { rad };
    use windows_sys::Win32::Graphics::GdiPlus::*;
    let (wd, ht) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
    if wd <= 0.0 || ht <= 0.0 { return; }
    if rad <= 0 {
        fill_rect_solid(dc, &r, c);
        return;
    }
    let mut g: *mut GpGraphics = ptr::null_mut();
    if GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
        let prev = SetDCBrushColor(dc, c);
        let (ob, op) = (SelectObject(dc, GetStockObject(DC_BRUSH)), SelectObject(dc, GetStockObject(NULL_PEN)));
        RoundRect(dc, r.left, r.top, r.right + 1, r.bottom + 1, rad, rad);
        SelectObject(dc, ob);
        SelectObject(dc, op);
        SetDCBrushColor(dc, prev);
        return;
    }
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); // pixel i spans [i, i+1): straight edges stay crisp
    let (x, y, d) = (r.left as f32, r.top as f32, (rad as f32).min(wd).min(ht));
    let mut path: *mut GpPath = ptr::null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);
    GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(path, x + wd - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(path, x + wd - d, y + ht - d, d, d, 0.0, 90.0);
    GdipAddPathArc(path, x, y + ht - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(path);
    let argb = 0xFF00_0000 | (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255); // COLORREF -> ARGB
    struct SolidBr(Cell<*mut GpSolidFill>);
    impl Drop for SolidBr { fn drop(&mut self) { let p = self.0.get(); if !p.is_null() { unsafe { GdipDeleteBrush(p as *mut GpBrush); } } } }
    thread_local! { static SOLID_BR: SolidBr = const { SolidBr(Cell::new(ptr::null_mut())) }; }
    let mut br = SOLID_BR.with(|b| b.0.get());
    if br.is_null() {
        if GdipCreateSolidFill(argb, &mut br) == 0 && !br.is_null() { SOLID_BR.with(|b| b.0.set(br)); }
    } else {
        GdipSetSolidFillColor(br, argb);
    }
    if !br.is_null() { GdipFillPath(g, br as *mut GpBrush, path); }
    GdipDeletePath(path);
    GdipDeleteGraphics(g);
}

pub(crate) unsafe fn text(dc: HDC, s: &str, mut r: RECT, c: u32, flags: u32) {
    SetTextColor(dc, c);
    thread_local! { static WIDE: RefCell<Vec<u16>> = RefCell::new(Vec::with_capacity(128)); }
    WIDE.with_borrow_mut(|buf| {
        buf.clear();
        buf.extend(s.encode_utf16());
        DrawTextW(dc, buf.as_ptr(), buf.len() as i32, &mut r, flags | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS);
    });
}

/// The colour of an error: a red that reads on a light and on a dark window.
pub(crate) fn error_red() -> u32 { mix(winrust_common::style::rgb(224, 48, 48), pal().text, 0.25) }

/// A rounded highlight that eases in on hover and flashes in the accent colour on click; `base` is what it sits on.
pub(crate) unsafe fn glow(dc: HDC, key: i32, r: RECT, base: u32, to: u32, rad: i32, on: bool) {
    let (t, p) = (hv(key, on), press_t(key));
    if t > 0.01 || p > 0.0 { fill(dc, r, mix(mix(base, to, t), pal().accent, 0.45 * p), rad); }
}

/// A folder's colour label, 8 px round.
pub(crate) unsafe fn spot(dc: HDC, cx: i32, cy: i32, c: u32) {
    fill(dc, rc(cx - sc(4), cy - sc(4), cx + sc(4), cy + sc(4)), c, sc(8));
}

thread_local!(static FRAME: winrust_common::backbuf::BackBuffer = const { winrust_common::backbuf::BackBuffer::new() });

/// Everything painting the top of the window needs from its state, copied out so nothing is borrowed while drawing.
pub(super) struct Snap {
    pub(super) labels: Vec<String>, pub(super) tab_dirs: Vec<PathBuf>, pub(super) colors: Vec<Option<u32>>, pub(super) active: usize,
    pub(super) can_back: bool, pub(super) can_fwd: bool, pub(super) thumbs: bool, pub(super) edit: HWND, pub(super) dir: PathBuf,
}

impl Snap {
    fn take() -> Option<Self> {
        ST.with(|c| c.try_borrow().ok().map(|s| Self {
            labels: s.tabs.iter().map(|t| label(&t.dir)).collect(), tab_dirs: s.tabs.iter().map(|t| t.dir.clone()).collect(),
            colors: s.tabs.iter().map(|t| labels::color(&t.dir)).collect(), active: s.active,
            can_back: s.hist.pos > 0 || searching(), can_fwd: s.hist.pos + 1 < s.hist.v.len(), thumbs: s.thumbs, edit: s.edit, dir: s.dir.clone(),
        }))
    }
}

pub(super) struct Fonts { pub(super) txt: HFONT, pub(super) glyph: HFONT, pub(super) small: HFONT, pub(super) tiny: HFONT, pub(super) chip: HFONT }

impl Fonts {
    fn now() -> Self {
        let (text, icon) = (ui_face(), winrust_common::style::icon_face());
        let f = |px, face| kept_font(px, 400, face) as HFONT;
        Self { txt: f(13, text), glyph: f(16, icon), small: f(12, icon), tiny: f(10, icon), chip: f(12, text) }
    }
}

pub(crate) unsafe fn paint_chrome(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let wdc = BeginPaint(hwnd, &mut ps);
    let mut cr: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut cr);
    let Some(s) = Snap::take() else { EndPaint(hwnd, &ps); return };
    let dc = FRAME.with(|f| f.get(wdc, cr.right, cr.bottom));
    if dc.is_null() { EndPaint(hwnd, &ps); return; }
    BUSY.set(false);
    SetBkMode(dc, TRANSPARENT as i32);
    let (l, f) = (layout(cr.right, s.labels.len()), Fonts::now());
    let of = SelectObject(dc, f.txt);
    // keep the box open when an external popup like Win+V/Ditto took focus
    let edit_open = !s.edit.is_null() && (GetFocus() == s.edit || crate::edits::keep_edit_open());
    if win11::on() {
        win11::paint_strip(dc, hwnd, cr.right, l.tabs.get(s.active).copied().unwrap_or_default());
        paint_tabs::paint_tabs(dc, hwnd, cr.right, &l, &s, &f);
        win11::paint_rows(dc, hwnd, &cr, &l, &s, &f, edit_open);
    } else {
        fill_rect_solid(dc, &cr, pal().bg);
        winrust_common::style::backdrop(dc, cr, sc(100) as f32 / 100.0);
        paint_tabs::paint_tabs(dc, hwnd, cr.right, &l, &s, &f);
        paint_toolbar(dc, &l, &s, &f);
        paint_pill(dc, hwnd, &l, &s, &f, edit_open);
        fill(dc, rc(0, cr.bottom - 1, cr.right, cr.bottom), pal().line, 0); // hairline under the chrome
    }
    FRAME.with(|f| f.show(wdc, &cr));
    SelectObject(dc, of);
    if BUSY.get() { winrust_common::frames::next(hwnd, 4); } else { KillTimer(hwnd, 4); }
    EndPaint(hwnd, &ps);
}

/// The buttons of the compact layout.
unsafe fn paint_toolbar(dc: HDC, l: &Layout, s: &Snap, f: &Fonts) {
    let hot = HOT.get();
    SelectObject(dc, f.glyph);
    for (k, r, g, enabled) in [(BACK, l.back, "\u{E72B}", s.can_back), (FWD, l.fwd, "\u{E72A}", s.can_fwd), (UP, l.up, "\u{E74A}", true), (RELOAD, l.reload, "\u{E72C}", true), (SEARCH, l.search, "\u{E721}", true), (VIEW, l.view, if s.thumbs { "\u{E80A}" } else { "\u{E8FD}" }, true), (MORE, l.more, "\u{E712}", true)] {
        if r.right <= r.left { continue; }
        if enabled { glow(dc, k, r, pal().bg, pal().hover, sc(8), hot == k); }
        text(dc, g, r, if enabled { pal().text } else { off() }, DT_CENTER);
    }
    // the details pane toggle: lit while the pane is shown
    if l.side.right > l.side.left {
        let side_on = crate::details::enabled();
        let side_base = if side_on { mix(pal().bg, pal().accent, 0.16) } else { pal().bg };
        if side_on { fill(dc, l.side, side_base, sc(8)); }
        glow(dc, SIDE, l.side, side_base, pal().hover, sc(8), hot == SIDE);
        text(dc, "\u{E946}", l.side, if side_on { pal().accent } else { pal().text }, DT_CENTER);
    }

    // New button with its drop-down chevron
    if l.new.right > l.new.left {
        glow(dc, NEW, l.new, pal().bg, pal().hover, sc(8), hot == NEW);
        SelectObject(dc, f.glyph);
        text(dc, "\u{E710}", rc(l.new.left + sc(10), l.new.top, l.new.left + sc(26), l.new.bottom), pal().text, DT_CENTER);
        if l.new.right - l.new.left > sc(36) {
            SelectObject(dc, f.txt);
            text(dc, new_label(), rc(l.new.left + sc(30), l.new.top, l.new.right - sc(20), l.new.bottom), pal().text, DT_LEFT);
            SelectObject(dc, f.small);
            text(dc, "\u{E70D}", rc(l.new.right - sc(20), l.new.top, l.new.right - sc(6), l.new.bottom), pal().dim, DT_CENTER);
            SelectObject(dc, f.glyph);
        }
    }

    for (i, r) in l.cmds.iter().enumerate() {
        glow(dc, CMD + i as i32, *r, pal().bg, pal().hover, sc(8), hot == CMD + i as i32);
        text(dc, CMD_GLYPHS[i], *r, pal().text, DT_CENTER);
    }
}

/// The search scope at the right end of the address pill; empty while nothing is searched.
pub(super) unsafe fn paint_scope_chip(dc: HDC, hwnd: HWND, dir: &std::path::Path, within: RECT, f: &Fonts) -> RECT {
    let Some((chip_label, chip_w)) = scope_chip_metrics(hwnd, dir) else {
        SCOPE_RECT.set(rc(0, 0, 0, 0));
        return rc(0, 0, 0, 0);
    };
    let hot = HOT.get() == SCOPE;
    let sr = rc((within.right - sc(6) - chip_w).max(within.left + sc(44)), within.top + sc(5), within.right - sc(6), within.bottom - sc(5));
    SCOPE_RECT.set(sr);
    let chip_base = mix(pill(), pal().text, 0.08);
    fill(dc, sr, chip_base, sc(8));
    glow(dc, SCOPE, sr, chip_base, pal().hover, sc(8), hot);
    SelectObject(dc, f.chip);
    text(dc, &chip_label, sr, if hot { pal().text } else { pal().accent }, DT_CENTER);
    sr
}

/// The address pill of the compact layout: accent outline while it is being edited.
unsafe fn paint_pill(dc: HDC, hwnd: HWND, l: &Layout, s: &Snap, f: &Fonts, edit_open: bool) {
    let lit = hv(2000, edit_open);
    fill(dc, l.pill, mix(pal().line, pal().accent, lit), sc(18));
    fill(dc, rc(l.pill.left + 1, l.pill.top + 1, l.pill.right - 1, l.pill.bottom - 1), pill(), sc(17));
    SelectObject(dc, f.glyph);
    let searching = SEARCHING.with_borrow(|s| s.clone());
    text(dc, if recent() && !asking() { "\u{E823}" } else if searching.is_some() || asking() { "\u{E721}" } else { "\u{E838}" }, rc(l.pill.left + sc(10), l.pill.top, l.pill.left + sc(38), l.pill.bottom), mix(pal().dim, pal().accent, lit), DT_CENTER);
    let sr = paint_scope_chip(dc, hwnd, &s.dir, l.pill, f);
    // not being edited: the path as clickable parts, like Windows 11 Explorer ("C: > Users > me"); the edit box is hidden
    if !edit_open {
        let (x0, x1) = (l.pill.left + sc(40), if sr.right > sr.left { sr.left - sc(8) } else { l.pill.right - sc(24) });
        let (t, b) = (l.pill.top + sc(5), l.pill.bottom - sc(5));
        if let Some(q) = &searching {
            clear_breadcrumbs();
            SelectObject(dc, f.txt);
            text(dc, &if recent() { recent_label().to_string() } else { trf!("rust_explorer.results_for", q = q) }, rc(x0 + sc(6), l.pill.top, x1.max(x0 + sc(6)), l.pill.bottom), pal().accent, DT_LEFT);
        } else {
            paint_breadcrumbs(dc, &s.dir, x0, x1, t, b, HOT.get(), f.txt, f.small);
        }
    } else {
        clear_breadcrumbs();
    }
}
