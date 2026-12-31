//! Paints the title bar, the address row and the command bar. Everything is flat: no frame beside the two boxes and no shadow.
use super::*;
use crate::ui::paint::{Fonts, Snap};

/// The title bar's ground and the foot of the open tab, which runs into the row below it.
pub(crate) unsafe fn paint_strip(dc: HDC, hwnd: HWND, cw: i32, open: RECT) {
    fill_rect_solid(dc, &rc(0, 0, cw, sc(STRIP_H)), pal().bg);
    caption::paint_buttons(dc, GetParent(hwnd), cw);
    if open.right <= open.left { return; }
    let foot = sc(6);
    for (l, side) in [(open.left - foot, open.left - 2 * foot), (open.right, open.right)] {
        fill_rect_solid(dc, &rc(l, open.bottom - foot, l + foot, open.bottom), layer());
        fill(dc, rc(side, open.bottom - 2 * foot, side + 2 * foot, open.bottom), pal().bg, 2 * foot);
    }
}

/// A flat button of the two rows: its ground while it is lit, its glyph, its word and the chevron of its menu.
struct Button<'a> { key: i32, r: RECT, glyph: &'a str, word: &'a str, chevron: bool, on: bool }

unsafe fn button(dc: HDC, f: &Fonts, base: u32, hot: i32, can: bool, b: Button) {
    if b.r.right <= b.r.left { return; }
    let base = if b.on { let lit = over(base); fill(dc, b.r, lit, sc(8)); lit } else { base };
    if can { glow(dc, b.key, b.r, base, over(base), sc(8), hot == b.key); }
    let ink = if can { pal().text } else { mix(base, pal().dim, 0.5) };
    SelectObject(dc, f.glyph as HGDIOBJ);
    if !wide(&b.r) { text(dc, b.glyph, b.r, ink, DT_CENTER); return; }
    text(dc, b.glyph, rc(b.r.left + sc(10), b.r.top, b.r.left + sc(28), b.r.bottom), ink, DT_CENTER);
    SelectObject(dc, f.txt as HGDIOBJ);
    text(dc, b.word, rc(b.r.left + sc(35), b.r.top, b.r.right - sc(if b.chevron { 22 } else { 6 }), b.r.bottom), ink, DT_LEFT);
    if b.chevron {
        SelectObject(dc, f.tiny as HGDIOBJ);
        text(dc, "\u{E70D}", rc(b.r.right - sc(22), b.r.top, b.r.right - sc(8), b.r.bottom), if can { pal().dim } else { ink }, DT_CENTER);
    }
}

/// A text box: with the focus it has the accent line along its lower edge.
unsafe fn text_box(dc: HDC, r: RECT, focus: f32) {
    let line = outline();
    fill(dc, r, line, sc(8));
    if focus > 0.01 {
        // the line follows the round corners: the lower part of the same shape
        let clip = SaveDC(dc);
        IntersectClipRect(dc, r.left, r.bottom - sc(2), r.right, r.bottom);
        fill(dc, r, mix(line, pal().accent, focus), sc(8));
        RestoreDC(dc, clip);
        fill(dc, rc(r.left + 1, r.top + 1, r.right - 1, r.bottom - sc(2)), field(), sc(6));
    } else {
        fill(dc, rc(r.left + 1, r.top + 1, r.right - 1, r.bottom - 1), field(), sc(7));
    }
}

/// The address row and the command bar.
pub(in crate::ui) unsafe fn paint_rows(dc: HDC, hwnd: HWND, cr: &RECT, l: &Layout, s: &Snap, f: &Fonts, edit_open: bool) {
    let hot = HOT.get();
    let (row, bar) = (rc(0, sc(STRIP_H), cr.right, l.pill.bottom + sc(8)), rc(0, l.pill.bottom + sc(8), cr.right, cr.bottom));
    fill_rect_solid(dc, &row, layer());
    fill_rect_solid(dc, &bar, listbg());
    let can = Can::now();
    SHOWN.set(can);

    for (key, r, glyph, can) in [(BACK, l.back, "\u{E72B}", s.can_back), (FWD, l.fwd, "\u{E72A}", s.can_fwd), (UP, l.up, "\u{E74A}", true), (RELOAD, l.reload, "\u{E72C}", true)] {
        button(dc, f, layer(), hot, can, Button { key, r, glyph, word: "", chevron: false, on: false });
    }
    paint_address(dc, hwnd, l, s, f, edit_open && !asking());
    paint_search(dc, l, s, f, edit_open && asking());

    let ground = listbg();
    let put = |key: i32, r: RECT, glyph: &str, word: &str, chevron: bool, on: bool| button(dc, f, ground, hot, can.key(key), Button { key, r, glyph, word, chevron, on });
    put(NEW, l.new, "\u{E710}", new_label(), true, false);
    for (i, r) in l.cmds.iter().enumerate() { put(CMD + i as i32, *r, CMD_GLYPHS[i], "", false, false); }
    put(SHARE, l.share, "\u{E72D}", "", false, false);
    put(SORT, l.sort, "\u{E8CB}", sort_label(), true, false);
    put(VIEW, l.view, if s.thumbs { "\u{E80A}" } else { "\u{E8FD}" }, viewmode::title(), true, false);
    put(MORE, l.more, "\u{E712}", "", false, false);
    put(SIDE, l.side, "\u{E8A0}", side_label(), false, crate::details::enabled());
    for x in &l.seps { fill_rect_solid(dc, &rc(*x, l.more.top + sc(8), x + 1, l.more.bottom - sc(8)), mix(ground, pal().text, 0.12)); }
    fill_rect_solid(dc, &rc(0, cr.bottom - 1, cr.right, cr.bottom), mix(ground, pal().text, 0.07));
}

/// The glyph of the place on screen, as at the start of Explorer's address.
fn place_glyph(s: &Snap) -> &'static str {
    if recent() { "\u{E823}" } else if searching() { "\u{E721}" } else if crate::is_home(&s.dir) { "\u{E80F}" } else if crate::is_network(&s.dir) { "\u{E968}" } else { "\u{E7F4}" }
}

unsafe fn paint_address(dc: HDC, hwnd: HWND, l: &Layout, s: &Snap, f: &Fonts, open: bool) {
    let focus = hv(2000, open);
    text_box(dc, l.pill, focus);
    SelectObject(dc, f.glyph as HGDIOBJ);
    text(dc, place_glyph(s), rc(l.pill.left + sc(8), l.pill.top, l.pill.left + sc(36), l.pill.bottom), mix(pal().text, pal().dim, 0.5), DT_CENTER);
    let chip = crate::ui::paint::paint_scope_chip(dc, hwnd, &s.dir, l.pill, f);
    if open { clear_breadcrumbs(); return; }
    let (x0, x1) = (l.pill.left + sc(38), if chip.right > chip.left { chip.left } else { l.pill.right } - sc(8));
    match search_query() {
        Some(q) => {
            clear_breadcrumbs();
            SelectObject(dc, f.txt as HGDIOBJ);
            text(dc, &if recent() { recent_label().to_string() } else { trf!("rust_explorer.results_for", q = q) }, rc(x0 + sc(4), l.pill.top, x1.max(x0), l.pill.bottom), pal().text, DT_LEFT);
        }
        None => paint_breadcrumbs(dc, &s.dir, x0, x1, l.pill.top + sc(3), l.pill.bottom - sc(3), HOT.get(), f.txt, f.tiny),
    }
}


/// The search box: what it would search while it is empty, the query while the list shows its hits.
unsafe fn paint_search(dc: HDC, l: &Layout, s: &Snap, f: &Fonts, open: bool) {
    let r = l.search;
    if r.right <= r.left { return; }
    let key = hv(SEARCH, HOT.get() == SEARCH && !open);
    text_box(dc, r, hv(2001, open));
    if key > 0.01 { fill(dc, rc(r.left + 1, r.top + 1, r.right - 1, r.bottom - 1), mix(field(), over(field()), key * 0.6), sc(7)); }
    let query = search_query().filter(|_| !recent());
    let end = clear_rect(l);
    SelectObject(dc, f.small as HGDIOBJ);
    if query.is_some() && !open {
        glow(dc, CLEAR, rc(end.left + sc(2), end.top + sc(4), end.right - sc(4), end.bottom - sc(4)), field(), over(field()), sc(8), HOT.get() == CLEAR);
        text(dc, "\u{E711}", end, pal().text, DT_CENTER);
    } else {
        text(dc, "\u{E721}", end, mix(pal().dim, pal().text, 0.3), DT_CENTER);
    }
    if open { return; }
    SelectObject(dc, f.txt as HGDIOBJ);
    let (words, ink) = match query {
        Some(q) => (q, pal().text),
        None => (crate::finding::search_hint(search_scope(), &s.dir), pal().dim),
    };
    text(dc, &words, rc(r.left + sc(11), r.top, end.left, r.bottom), ink, DT_LEFT);
}

/// The sign that this column sorts the list: a small chevron above its title.
pub(crate) unsafe fn chevron_above(dc: HDC, r: RECT, up: bool) {
    SetBkMode(dc, TRANSPARENT as i32);
    let old = SelectObject(dc, kept_font(8, 400, winrust_common::style::icon_face()) as HGDIOBJ);
    text(dc, if up { "\u{E70E}" } else { "\u{E70D}" }, rc(r.left, r.top, r.right, r.top + sc(9)), pal().dim, DT_CENTER);
    SelectObject(dc, old);
}
