//! The tabs: in a row of their own, or in the title bar of the Windows 11 layout.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use super::paint::{Fonts, Snap};

pub(super) unsafe fn paint_tabs(dc: HDC, hwnd: HWND, cw: i32, l: &Layout, s: &Snap, f: &Fonts) {
    let hot = HOT.get();
    // Windows 11: a flat tab that runs into the row below it, instead of a pill with an accent line
    let w11 = win11::on();
    let (open, lit) = if w11 { (win11::layer(), win11::over(pal().bg)) } else { (pal().active, pal().hover) };
    let drag = TABDRAG.get().filter(|d| d.moved);
    for (i, t) in l.tabs.iter().enumerate() {
        if t.right <= t.left { continue; }
        let on = i == s.active;
        let (th, ta) = (hv(TAB + i as i32, hot == TAB + i as i32 || hot == CLOSE + i as i32), hv(TAB_ACTIVE + i as i32, on));
        let p = press_t(TAB + i as i32);
        let base = mix(mix(mix(pal().bg, lit, th), open, ta), pal().accent, 0.35 * p);
        let (picked, pulled) = drag.map_or((false, false), |d| (d.from == i, d.from == i && d.outside && (l.tabs.len() > 1 || !d.target.is_null())));
        // the dragged tab is dimmed in its old place (or lit while it is being pulled out into a new window)
        let shape = if !w11 { *t } else { rc(t.left, t.top, t.right, t.bottom + sc(if on { 8 } else { -4 })) }; // the row below covers the rest
        if !w11 || base != pal().bg || pulled {
            fill(dc, shape, if pulled { mix(base, pal().accent, 0.45) } else if picked { mix(base, pal().bg, 0.55) } else { base }, sc(if w11 { 14 } else { 8 }));
        }
        // a line between two tabs that both lie flat
        if w11 && !on && i + 1 != s.active && th < 0.01 && hot != TAB + i as i32 + 1 && t.right < l.plus.left {
            fill_rect_solid(dc, &rc(t.right, t.top + sc(8), t.right + 1, t.bottom - sc(12)), mix(pal().bg, pal().text, 0.14));
        }
        if ta > 0.01 && !w11 {
            let half = sc(12).min((t.right - t.left) / 2);
            let cx = (t.left + t.right) / 2;
            fill(dc, rc(cx - half, t.bottom - sc(3), cx + half, t.bottom), mix(open, pal().accent, ta), sc(3));
        }
        let close = l.close[i];
        let (mut text_r, has_spot) = tab_caption(*t, close, s.colors[i].is_some());
        nav_icons::draw_tab_icon(dc, hwnd, &s.tab_dirs[i], *t, close, s.colors[i], ta, f.small, &mut text_r, has_spot);
        SelectObject(dc, f.txt);
        if text_r.right > text_r.left { text(dc, &s.labels[i], text_r, mix(pal().dim, pal().text, ta.max(th)), DT_LEFT); }
        if l.close[i].right > 0 && (on || th > 0.05) {
            let c = l.close[i];
            glow(dc, CLOSE + i as i32, c, mix(pal().bg, open, ta), lit, sc(6), hot == CLOSE + i as i32);
            SelectObject(dc, f.small);
            text(dc, "\u{E711}", c, mix(pal().dim, pal().text, if hot == CLOSE + i as i32 { 1.0 } else { 0.4 }), DT_CENTER);
        }
    }
    // where a dragged tab would land: the halo in that gap (also while a tab from another explorer is over this window),
    // and a ghost of a locally dragged tab following the pointer
    let local = drag.filter(|d| !d.outside && l.tabs.len() > 1);
    if let Some(slot) = local.map(|d| d.slot).or(REMOTE_HOVER.get()) {
        let gx = tab_gap_x(&l.tabs, slot, sc(12), sc(2));
        fill(dc, rc(gx - sc(5), sc(12), gx + sc(5), sc(32)), mix(pal().bg, pal().accent, 0.28), sc(5));
    }
    if let Some(d) = local
        && let (Some(from_t), Some(from_label)) = (l.tabs.get(d.from), s.labels.get(d.from)) {
            let gw = (from_t.right - from_t.left).clamp(sc(76), sc(180));
            let gl = (d.x - gw / 2).clamp(sc(8), (cw - sc(8) - gw).max(sc(8)));
            let g = rc(gl, sc(11), gl + gw, sc(33));
            fill(dc, g, pal().accent, sc(8));
            fill(dc, rc(g.left + 1, g.top + 1, g.right - 1, g.bottom - 1), mix(open, pal().accent, 0.10), sc(7));
            SelectObject(dc, f.txt);
            text(dc, from_label, rc(g.left + sc(10), g.top, g.right - sc(10), g.bottom), pal().text, DT_LEFT);
        }
    SelectObject(dc, f.small);
    for (k, r, g, enabled) in [(TABS_PREV, l.tabs_prev, "\u{E76B}", l.can_prev()), (TABS_NEXT, l.tabs_next, "\u{E76C}", l.can_next())] {
        if r.right <= r.left { continue; }
        if enabled { glow(dc, k, r, pal().bg, lit, sc(6), hot == k); }
        text(dc, g, r, if enabled { mix(pal().dim, pal().text, if hot == k { 1.0 } else { 0.4 }) } else { off() }, DT_CENTER);
    }
    if l.plus.right > l.plus.left {
        glow(dc, PLUS, l.plus, pal().bg, lit, sc(6), hot == PLUS);
        text(dc, "\u{E710}", l.plus, pal().dim, DT_CENTER);
    }
}
