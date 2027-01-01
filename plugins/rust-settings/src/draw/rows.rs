//! The rows of a page: their cards, texts, switches, sliders, fields and pictures.

use super::cache::{preview_picture, program_icon};
use super::glyphs::glyph;
use super::values::{Value, value, value_switch, value_text};
use super::video::walls_row;
use super::*;

/// The colour of what is chosen in the picture of the displays, and the frame around it.
unsafe fn arrange(mem: HDC, ink: &mut Ink, a: &App, t: &Theme, bx: RECT, p: &dyn Fn(i32) -> i32) {
    let rd = |v: i32| if t.square { 0 } else { p(v) };
    let map = arr_map(&a.layout, bx);
    let sel = display::selected_index();
    for (j, m) in a.layout.iter().enumerate() {
        let (x, y) = match &a.arr {
            Some(d) if d.idx == j => d.cur,
            _ => (m.x, m.y),
        };
        let ((x0, y0), (x1, y1)) = (map.dev(x, y), map.dev(x + m.w, y + m.h));
        let mr = RECT { left: x0 + p(1), top: y0 + p(1), right: x1 - p(1), bottom: y1 - p(1) };
        let dragging = a.arr.as_ref().is_some_and(|d| d.idx == j);
        let face = if j == sel { mix(t.accent, t.bg, if dragging { 0.2 } else { 0.0 }) } else { mix(t.card, t.fg, 0.12) };
        unsafe {
            glass::with_canvas(mem, |g| {
                glass::fill_rounded_on(g, mr, face, 1.0, rd(8));
                glass::outline(g, mr, t.fg, if j == sel { 0.5 } else { 0.2 }, 1.0, rd(8));
                if m.primary {
                    let bar = RECT { left: (x0 + x1) / 2 - p(14), top: y1 - p(10), right: (x0 + x1) / 2 + p(14), bottom: y1 - p(7) };
                    glass::fill_rounded_on(g, bar, if j == sel { t.on_accent } else { t.dim }, 1.0, rd(3));
                }
            });
        }
        ink.bold(20.0, &(j + 1).to_string(), mr, if j == sel { t.on_accent } else { t.fg }, DT_CENTER);
    }
}

pub(super) unsafe fn paint_rows(mem: HDC, a: &App, t: Theme, view: RECT, scroll: i32, hover: Option<usize>, ink: &mut Ink) {
    unsafe {
        let Some(pg) = a.pages.get(a.page) else { return };
        let rows = &pg.rows;
        let cw = view.right;
        let p = |v: i32| (v as f64 * (a.dpi as f64 / 96.0)) as i32;
        let rd = |v: i32| if t.square { 0 } else { p(v) };
        let (body, small) = (a.fonts[0], a.fonts[3]);
        // a switch at the right end of a row with its state in words before it; None is drawn disabled
        let switch = |ink: &mut Ink, i: usize, r: RECT, on: Option<bool>| -> i32 {
            let at = fx::FX.with_borrow_mut(|f| f.knob(i, on == Some(true))); // the knob glides
            let right = r.right - p(PAD);
            glass::with_canvas(mem, |g| glass::switch(g, right, (r.top + r.bottom) / 2, on.map(|_| at), &t, a.dpi, hover == Some(i)));
            let word = if on == Some(true) { tr!("rust_settings.on") } else { tr!("rust_settings.off_3") };
            let w = text_width(mem, body, word);
            let end = right - p(52);
            ink.body(BODY, word, RECT { left: end - w - p(4), right: end, ..r }, if on.is_some() { t.fg } else { t.dim }, DT_RIGHT);
            end - w - p(16)
        };
        let (cl, cr) = col(cw, a.dpi);
        let tops = row_tops(rows);
        let two = layout_columns(rows);
        let row_y = |i: usize| p(ROWS_TOP + tops[i]) - scroll;
        let row_rect = |i: usize| {
            let (l, r) = row_x(rows, i, cl, cr, p(COLUMN_GAP));
            RECT { left: l, top: row_y(i), right: r, bottom: row_y(i) + p(row_height(&rows[i])) }
        };
        let bare = |r: &Row| matches!(r, Row::Header(_) | Row::Hero(..) | Row::Aside | Row::Preview(_));
        glass::with_canvas(mem, |g| {
            let mut from = 0;
            while from < rows.len() {
                let mut end = from + 1;
                while end < rows.len() && joined(&rows[end - 1], &rows[end]) { end += 1; }
                let r = RECT { bottom: row_rect(end - 1).bottom, ..row_rect(from) };
                if !bare(&rows[from]) && r.bottom > view.top && r.top < view.bottom {
                    // Keep normal cards unclipped so corners and gradients stay consistent across scroll tiles.
                    const FULL_CARD_MAX_H: i32 = 8192;
                    let card = if r.bottom - r.top <= FULL_CARD_MAX_H {
                        r
                    } else {
                        RECT { top: r.top.max(view.top - p(60)), bottom: r.bottom.min(view.bottom + p(60)), ..r }
                    };
                    glass::card(g, card, &t, rd(8));
                }
                from = end;
            }
        });
        let mut playing: Option<winrust_common::live_wallpaper::Live> = None;
        let mut preview: Option<(Option<std::path::PathBuf>, Option<std::time::SystemTime>)> = None;
        let found = a.found.as_ref().and_then(|(section, name)| find::place(rows, section, name));
        let first_row = if two { 0 } else { (0..rows.len()).find(|&i| row_rect(i).bottom > view.top).unwrap_or(rows.len()) };
        let mut top_ctx: Option<(RECT, bool, bool, &str, bool, f32)> = None;
        for (i, whole_row) in rows.iter().enumerate().skip(first_row) {
            let r = row_rect(i);
            if r.top > view.bottom {
                if two { continue; }
                break;
            }
            let (ctx_off, ctx_flash) = match whole_row {
                Row::CtxMenuItem(entry_idx, ..) => fx::FX.with_borrow_mut(|f| f.reorder_step(*entry_idx)),
                _ => (0.0, 0.0),
            };
            let ctx_dy = (ctx_off * p(row_height(whole_row)) as f32).round() as i32;
            let r = RECT { top: r.top + ctx_dy, bottom: r.bottom + ctx_dy, ..r };
            match whole_row {
                Row::Header(s) => {
                    ink.bold(BODY, s, RECT { left: r.left + p(1), top: r.top + p(14), ..r }, t.fg, DT_LEFT);
                    continue;
                }
                Row::Hero(kind, title, sub) => {
                    super::hero::paint(mem, ink, a, &t, r, *kind, title, sub, hover == Some(i));
                    continue;
                }
                Row::Title(title, sub) => {
                    ink.bold(20.0, title, RECT { left: r.left + p(22), right: r.right - p(16), top: r.top + p(24), bottom: r.top + p(54) }, t.fg, DT_LEFT);
                    ink.body(BODY, sub, RECT { left: r.left + p(22), right: r.right - p(16), top: r.top + p(60), bottom: r.top + p(86) }, t.dim, DT_LEFT);
                    continue;
                }
                Row::Aside => continue,
                Row::CtxMenuItem(_, sep, first_item, label, custom) if ctx_flash > 0.0 => {
                    top_ctx = Some((r, *sep, *first_item, label.as_str(), *custom, ctx_flash));
                    continue;
                }
                _ => {}
            }
            let single = !(i > 0 && joined(&rows[i - 1], whole_row)) && rows.get(i + 1).is_none_or(|n| !joined(whole_row, n));
            let part_of_card = i > 0 && joined(&rows[i - 1], whole_row);
            let k = if hover == Some(i) { fx::FX.with_borrow_mut(|f| f.row_hover(hover)) } else { 0.0 };
            let (row, hint) = match whole_row {
                Row::Hint(inner, h) => (plain(inner), Some(h.as_str())),
                r => (plain(r), None),
            };
            // facts stand close together, without lines; pictures and lists edited in place draw their own
            let quiet = matches!(row, Row::Info(..) | Row::State(..) | Row::Styles(_) | Row::Walls(..) | Row::Swatches(_) | Row::Preview(_) | Row::Arrange(_)
                | Row::BarPreview(..) | Row::BarPosition(_) | Row::BarMenuItem(..) | Row::CtxMenuItem(..) | Row::Detail(_));
            glass::with_canvas(mem, |g| {
                if part_of_card && ctx_dy == 0 && !quiet {
                    glass::fill_rounded_on(g, RECT { bottom: r.top + 1, ..r }, t.sep, 1.0, 0);
                }
                if hover == Some(i) && opens(row) {
                    let area = if single { r } else { RECT { left: r.left + 1, top: r.top + 1, right: r.right - 1, bottom: r.bottom } };
                    glass::fill_rounded_on(g, area, t.fg, if t.light { 0.025 } else { 0.035 } * k, if single { rd(8) } else { 0 });
                }
                if found == Some(i) {
                    // the row a search result opened, until another page opens
                    glass::fill_rounded_on(g, r, t.accent, 0.10, rd(8));
                    glass::outline(g, r, t.accent, 0.9, p(2) as f32, rd(8));
                }
            });
            let icon = glyph(whole_row);
            if let Some(icon) = icon {
                ink.icon(20.0, icon, RECT { left: r.left + p(16), right: r.left + p(40), ..r }, t.fg, DT_CENTER);
            }
            let nested = matches!(row, Row::Info(..)) && rows[..i].iter().rev().find(|x| !matches!(x, Row::Info(..))).is_some_and(|x| matches!(x, Row::Adapter(..)));
            let left = r.left + p(if icon.is_some() || nested { TEXT_X } else { PAD });
            let inner = RECT { left, right: r.right - p(PAD), ..r };
            match row {
                Row::Header(_) | Row::Hint(..) | Row::Hero(..) | Row::Title(..) | Row::Sub(_) | Row::Aside => {}
                Row::Menu(e) => {
                    let end = switch(ink, i, r, Some(e.on));
                    menu_row(ink, e, r, RECT { right: end, ..inner }, &t, &p);
                }
                Row::Detail(d) => paint_detail(ink, mem, a, &t, d, r, inner, &p),
                Row::Optional(_, title, on) => {
                    let end = switch(ink, i, r, Some(*on));
                    row_label(ink, title, hint, r, RECT { right: end, ..inner }, t.fg, t.dim, &p);
                }
                Row::Toggle { label, .. } => {
                    let end = switch(ink, i, r, value_switch(i, row));
                    row_label(ink, label, hint, r, RECT { right: end, ..inner }, t.fg, t.dim, &p);
                }
                Row::Switch(label, _, op) => {
                    let hint = if t.themed && matches!(op, Op::Aurora) { Some(look::colors::original_hint()) } else { hint };
                    let v = value_switch(i, row);
                    let end = switch(ink, i, r, v);
                    row_label(ink, label, hint, r, RECT { right: end, ..inner }, if v.is_some() { t.fg } else { t.dim }, t.dim, &p);
                }
                Row::Info(label, value) => {
                    // the values stand in a column of their own, as in Windows' specifications; a long label moves its value on
                    let room = inner.right - inner.left;
                    let lw = text_width(mem, body, label).min(room / 2);
                    let at = inner.left + (lw + p(24)).max(p(240).min(room * 2 / 5));
                    ink.body(BODY, label, RECT { right: inner.left + lw + p(2), ..inner }, t.fg, DT_LEFT);
                    ink.body(BODY, value, RECT { left: at, ..inner }, t.dim, DT_LEFT);
                }
                Row::State(label, value, tone) => {
                    let (color, check) = match tone {
                        Tone::Good => (good(&t), true),
                        Tone::Todo => (if t.themed { t.warn } else { t.accent }, false),
                        Tone::Off => (t.dim, false),
                    };
                    let vr = inner.right - if check { p(22) } else { 0 };
                    // with a hint the value is short and the label a long title: the label gets the rest
                    let lr = match hint {
                        Some(_) => (vr - text_width(mem, body, value) - p(16)).max(inner.left),
                        None => inner.left + text_width(mem, body, label).min((inner.right - inner.left) / 2),
                    };
                    row_label(ink, label, hint, r, RECT { right: lr, ..inner }, t.fg, t.dim, &p);
                    ink.body(BODY, value, RECT { left: lr + p(16), right: vr, ..inner }, color, DT_RIGHT);
                    if check {
                        ink.icon(14.0, "\u{E73E}", inner, color, DT_RIGHT);
                    }
                }
                Row::Progress(label, pct) => {
                    let pct_s = format!("{pct}%");
                    let pw = text_width(mem, body, &pct_s);
                    let top_r = RECT { top: r.top + p(8), bottom: r.top + p(30), ..inner };
                    ink.body(BODY, label, RECT { right: top_r.right - pw - p(12), ..top_r }, t.fg, DT_LEFT);
                    ink.body(BODY, &pct_s, top_r, t.dim, DT_RIGHT);
                    let bar = RECT { left: inner.left, top: r.top + p(35), right: inner.right, bottom: r.top + p(39) };
                    let w = (bar.right - bar.left) * i32::from((*pct).min(100)) / 100;
                    glass::with_canvas(mem, |g| {
                        glass::fill_rounded_on(g, bar, t.fg, 0.2, rd(4));
                        glass::fill_rounded_on(g, RECT { right: bar.left + w, ..bar }, if *pct >= 90 { t.bad } else { t.accent }, 1.0, rd(4));
                    });
                    if let Some(h) = hint {
                        ink.body(SMALL, h, RECT { top: r.top + p(43), bottom: r.top + p(61), ..inner }, t.dim, DT_LEFT);
                    }
                }
                Row::Cycle(label, _, op) => {
                    let gallery = matches!(op, Op::Gallery);
                    let open = if gallery { matches!(rows.get(i + 1), Some(Row::Styles(0))) } else { a.pick.as_ref().is_some_and(|pk| pk.row == i) };
                    let list = gallery || listed(*op);
                    // a list unfolds; what asks for a text shows a pencil; the rest goes on to its next value
                    let mark = if list { Some(if gallery && open { "\u{E70E}" } else { "\u{E70D}" }) } else if asks(*op) { Some("\u{E70F}") } else { None };
                    let value = value_text(i, row);
                    let room = inner.right - inner.left;
                    let mut end = inner.right;
                    if matches!(op, Op::Topology) && !list {
                        let w = text_width(mem, body, &value).min(room / 2);
                        end -= w + p(4);
                        ink.body(BODY, &value, RECT { left: end, ..inner }, t.dim, DT_RIGHT);
                    } else {
                        let w = (text_width(mem, body, &value) + p(if mark.is_some() { 46 } else { 24 })).max(p(130)).min(room * 3 / 5);
                        let f = RECT { left: inner.right - w, right: inner.right, top: (r.top + r.bottom) / 2 - p(16), bottom: (r.top + r.bottom) / 2 + p(16) };
                        glass::with_canvas(mem, |g| glass::field(g, f, &t, rd(8), if open { 1.0 } else { k }));
                        let text_r = RECT { left: f.left + p(11), right: f.right - p(if mark.is_some() { 32 } else { 11 }), ..f };
                        ink.body(BODY, &value, text_r, t.fg, if mark.is_some() { DT_LEFT } else { DT_CENTER });
                        if let Some(mark) = mark {
                            ink.icon(12.0, mark, RECT { left: f.right - p(30), right: f.right - p(6), ..f }, t.dim, DT_CENTER);
                        }
                        end = f.left;
                    }
                    row_label(ink, label, hint, r, RECT { right: (end - p(16)).max(inner.left), ..inner }, t.fg, t.dim, &p);
                }
                Row::Adapter(ad, open) => {
                    let lit = ad.up && ad.internet != Some(false);
                    ink.icon(20.0, if ad.wifi { "\u{E701}" } else { "\u{E839}" }, RECT { left: r.left + p(16), right: r.left + p(40), ..r }, if lit { t.fg } else { t.dim }, DT_CENTER);
                    let st = ad.status();
                    let sw = text_width(mem, small, &st);
                    let sr = RECT { right: r.right - p(48), ..inner };
                    row_label(ink, &ad.name, Some(&ad.summary()), r, RECT { left: r.left + p(TEXT_X), right: sr.right - sw - p(28), ..inner }, t.fg, t.dim, &p);
                    ink.body(SMALL, &st, sr, if ad.up && ad.internet == Some(true) { t.online.unwrap_or(t.dim) } else { t.dim }, DT_RIGHT);
                    let dot = p(7);
                    let (dx, cy) = (sr.right - sw - p(8) - dot, (r.top + r.bottom) / 2);
                    let dc = match (ad.up, ad.internet) {
                        (false, _) => t.off,
                        (_, Some(true)) => t.online.unwrap_or(t.good),
                        (_, Some(false)) => warn(&t),
                        _ => t.accent,
                    };
                    shape(mem, RECT { left: dx, top: cy - dot / 2, right: dx + dot, bottom: cy - dot / 2 + dot }, dc, rd(dot));
                    ink.icon(12.0, if *open { "\u{E70E}" } else { "\u{E70D}" }, end_box(r, &p), t.fg, DT_CENTER);
                }
                Row::Wifi(nw, note) => {
                    let connected = t.online.unwrap_or(t.accent);
                    let busy = a.connecting.as_ref().is_some_and(|c| c.0 == nw.ssid);
                    // signal: four rising bars, the lit ones in the text colour (accent when connected)
                    let (bw, gap, bh) = (p(3), p(2), p(15));
                    let (bx, by) = (r.left + p(19), (r.top + r.bottom + bh) / 2);
                    for k in 0..4 {
                        let h = bh * (k + 1) / 4;
                        let lit = (k as u32) < bars(nw.quality);
                        let c = if !lit { t.off } else if nw.connected { connected } else { t.fg };
                        let x = bx + k * (bw + gap);
                        shape(mem, RECT { left: x, top: by - h, right: x + bw, bottom: by }, c, rd(2));
                    }
                    let tl = RECT { left: r.left + p(TEXT_X), right: r.right - p(52), ..inner };
                    let mid = (r.top + r.bottom) / 2;
                    ink.body(BODY, &nw.ssid, RECT { top: mid - p(20), bottom: mid + p(1), ..tl }, t.fg, DT_LEFT);
                    let sub = if busy { tr!("rust_settings.connecting") } else { note.as_str() };
                    ink.body(SMALL, sub, RECT { top: mid, bottom: mid + p(18), ..tl }, if busy { t.accent } else if nw.connected { connected } else { t.dim }, DT_LEFT);
                    if nw.connected {
                        ink.icon(14.0, "\u{E73E}", end_box(r, &p), connected, DT_CENTER);
                    } else if nw.sec.is_none_or(|s| s.needs_key()) && nw.profile.is_none() {
                        ink.icon(14.0, "\u{E72E}", end_box(r, &p), t.dim, DT_CENTER);
                    }
                }
                Row::Item(label, value, cmd) => paint_item(mem, ink, a, &t, r, inner, hint, label, value, cmd, k, &p),
                Row::Preview(k) => {
                    let top = r.top - p(ROW_H * *k as i32);
                    let h = p(ROW_H * 4 - 12);
                    let w = (h * GetSystemMetrics(SM_CXSCREEN) / GetSystemMetrics(SM_CYSCREEN).max(1)).min(r.right - r.left);
                    let sv = SaveDC(mem);
                    IntersectClipRect(mem, r.left, r.top, r.right, r.bottom);
                    let (path, mtime) = preview.get_or_insert_with(|| {
                        backdrop::shown(playing.get_or_insert_with(winrust_common::live_wallpaper::Live::load))
                    });
                    preview_picture(mem, RECT { left: r.left, top, right: r.left + w, bottom: top + h }, rd(12), (path.as_deref(), *mtime));
                    RestoreDC(mem, sv);
                }
                Row::PowerOrder => topbar_opts::position_ui::paint_power_order(mem, ink, r, &t, a.dpi),
                Row::BarMenuItem(ci, sep, first) => topbar_opts::barmenu_ui::paint_row(mem, ink, r, *ci, *sep, *first, &t, a.dpi),
                Row::CtxMenuItem(_, sep, first, label, custom) => menu::custom_ui::paint_row(mem, ink, r, label, *sep, *first, *custom, &t, a.dpi),
                Row::BarPreview(_, k) | Row::BarPosition(k) => {
                    let (top, sv, whole) = (r.top - p(ROW_H * *k as i32), SaveDC(mem), ink.clip);
                    IntersectClipRect(mem, r.left, r.top, r.right, r.bottom);
                    ink.clip = RECT { left: r.left, top: r.top.max(whole.top), right: r.right, bottom: r.bottom.min(whole.bottom) };
                    let pr = RECT { left: r.left, top, right: r.right, bottom: top + p(ROW_H * 2) };
                    if let Row::BarPreview(kind, _) = row { topbar_opts::preview::paint(mem, ink, pr, *kind, &t, a.dpi); } else { topbar_opts::position_ui::paint_position(mem, ink, pr, &t, a.dpi); }
                    (ink.clip, _) = (whole, RestoreDC(mem, sv));
                }
                Row::Walls(line, half) => walls_row(mem, a, &t, ink, r, line, *half, &mut playing),
                Row::Styles(k) | Row::Swatches(k) => {
                    // drawn whole in each of its two rows, clipped to it
                    let top = r.top - p(ROW_H * (*k % 2) as i32);
                    let sv = SaveDC(mem);
                    IntersectClipRect(mem, r.left, r.top, r.right, r.bottom);
                    let whole = ink.clip;
                    ink.clip = RECT { left: r.left, top: r.top.max(whole.top), right: r.right, bottom: r.bottom.min(whole.bottom) };
                    if matches!(row, Row::Swatches(_)) {
                        look::swatches(mem, ink, RECT { top, ..r }, &t, a.dpi);
                    } else {
                        let w = (r.right - r.left) / look::GALLERY_COLS as i32;
                        for c in 0..look::GALLERY_COLS {
                            let x = r.left + w * c as i32;
                            look::card(mem, ink, RECT { left: x, top, right: x + w, bottom: top + p(ROW_H * 2) }, *k as usize / 2 * look::GALLERY_COLS + c, &t, a.dpi);
                        }
                    }
                    ink.clip = whole;
                    RestoreDC(mem, sv);
                }
                Row::Arrange(k) => {
                    // the whole picture is drawn in every slot, clipped to it: scrolling shows the right part of it
                    let top = r.top - p(ROW_H * *k as i32);
                    let sv = SaveDC(mem);
                    IntersectClipRect(mem, r.left, r.top, r.right, r.bottom);
                    let whole = ink.clip;
                    ink.clip = RECT { left: r.left, top: r.top.max(whole.top), right: r.right, bottom: r.bottom.min(whole.bottom) };
                    arrange(mem, ink, a, &t, RECT { left: r.left + p(16), top: top + p(10), right: r.right - p(16), bottom: top + p(ROW_H * 4) - p(10) }, &p);
                    ink.clip = whole;
                    RestoreDC(mem, sv);
                }
                Row::Slider(label, dial, icon) => {
                    let (l, rt) = track_in(r.left, r.right, a.dpi);
                    let mut lab = RECT { right: l - p(68), ..inner };
                    if icon.is_some() {
                        // an app's icon on the left, like the Apps and Windows' own volume lists
                        let sz = p(24);
                        DrawIconEx(mem, r.left + p(16), (r.top + r.bottom - sz) / 2, program_icon(icon, sz), sz, sz, 0, null_mut(), DI_NORMAL);
                        lab.left = r.left + p(TEXT_X);
                    }
                    row_label(ink, label, hint, r, lab, t.fg, t.dim, &p);
                    let (v, measured) = match value(i, row) {
                        Some(Value::Kelvin(Some(k))) => (Some(winrust_common::night_light::fraction(k)), format!("{k} K")),
                        Some(Value::Level(v)) => (v, v.map_or("—".into(), |v| ((v * 100.0).round() as u32).to_string())),
                        Some(Value::Number(Some((v, n)))) => (Some(v), n.to_string()),
                        _ => (None, percent_text(None)),
                    };
                    let held = a.drag.as_ref().is_some_and(|d| d.dial == *dial);
                    glass::with_canvas(mem, |g| glass::slider(g, l, rt, (r.top + r.bottom) / 2, v, if held { 1.0 } else { k }, &t, a.dpi));
                    ink.body(BODY, &measured, RECT { left: l - p(72), right: l - p(18), ..inner }, t.fg, DT_RIGHT);
                }
            }
        }
        if let Some((r, sep, first_item, label, custom, flash)) = top_ctx {
            glass::with_canvas(mem, |g| {
                glass::fill_rounded_on(g, inset(r, p(3)), t.card, 0.94 * flash, rd(8));
                glass::fill_rounded_on(g, inset(r, p(3)), t.accent, 0.14 * flash, rd(8));
                glass::fill_rounded_on(g, RECT { left: r.left + p(6), top: r.top + p(12), right: r.left + p(9), bottom: r.bottom - p(12) }, t.accent, flash, rd(3));
            });
            menu::custom_ui::paint_row(mem, ink, r, label, sep, first_item, custom, &t, a.dpi);
        }
    }
}

fn layout_columns(rows: &[Row]) -> bool { second_column(rows).is_some() }

/// The whole card reacts to the pointer: a click on it leads somewhere, not to a control in it.
fn opens(row: &Row) -> bool {
    match row {
        Row::Item(_, _, cmd) => matches!(super::menu_ui::end(cmd), super::menu_ui::End::Chevron | super::menu_ui::End::Outside | super::menu_ui::End::Side(..)),
        Row::Adapter(..) | Row::Wifi(..) | Row::Menu(_) => true,
        _ => false,
    }
}

/// The value is typed.
fn asks(op: Op) -> bool {
    matches!(op, Op::Proxy | Op::Pac | Op::HotName | Op::HotPass | Op::NightSchedule | Op::IpCustom | Op::DnsCustom)
}
