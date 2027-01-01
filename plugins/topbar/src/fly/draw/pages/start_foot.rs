#![allow(unsafe_op_in_unsafe_fn)]
//! The foot of Start as in Windows 11: a darker strip with the account at the left and the power button at the right.

use super::*;

fn foot_color() -> u32 {
    if style().light() { mix(pal().bg, pal().dim, 0.06) } else { mix(pal().bg, 0, 0.22) }
}

/// The strip itself: the panel's own round corners at the bottom, a hairline on top.
unsafe fn strip(dc: HDC, w: i32, h: i32) {
    let (top, whole) = (h - FOOT, size(Kind::Start));
    let saved = SaveDC(dc);
    IntersectClipRect(dc, 0, sc(top), sc(w), sc(h));
    fill(dc, inset(r(0, 0, whole.0, h), 1), foot_color(), rr(winrust_common::style::MENU_CORNER_D));
    RestoreDC(dc, saved);
    fill(dc, RECT { left: 1, top: sc(top), right: sc(w) - 1, bottom: sc(top) + sc(1).max(1) }, mix(foot_color(), pal().text, 0.07), 0);
}

unsafe fn account(dc: HDC, w: i32, h: i32, f_txt: HFONT, over: Option<Act>) {
    let act = Act::Settings("ms-settings:yourinfo");
    let rc = account_button(h, w - MARGIN - 40);
    let name = i18n::account::display_name();
    let d = sc(28);
    let (x, y) = (rc.left + sc(8), (rc.top + rc.bottom - d) / 2);
    SelectObject(dc, f_txt);
    let wide_name = winrust_common::dwrite::measure_text(dc, name, 0, DT_SINGLELINE | DT_NOPREFIX).0;
    let lit = RECT { right: rc.right.min(x + d + sc(24) + wide_name), ..rc };
    glow(dc, lit.top * 4096 + lit.left + 1_000_000, over == Some(act), lit, foot_color(), mix(foot_color(), pal().text, 0.07), sc(8));
    if !crate::mac::draw_avatar(dc, x as f32, y as f32, d as f32) {
        let disc = RECT { left: x, top: y, right: x + d, bottom: y + d };
        fill(dc, disc, pal().accent, d);
        text(dc, &name.chars().take(1).collect::<String>().to_uppercase(), disc, on_accent(), DT_CENTER);
    }
    text(dc, name, RECT { left: x + d + sc(12), right: lit.right.max(x + d + sc(14)), ..rc }, pal().text, DT_LEFT);
}

pub(super) unsafe fn draw_start_footer(dc: HDC, w: i32, h: i32, f_glyph: HFONT, f_txt: HFONT, f_small: HFONT, over: Option<Act>) {
    if RectVisible(dc, &r(0, h - FOOT, w, h)) == 0 {
        return;
    }
    strip(dc, w, h);
    let base = foot_color();
    for (rc, a) in power_rects(w, h) {
        let key = rc.top * 4096 + rc.left + 1_000_000;
        match a {
            Act::PowerMenu => {
                let lit = mix(base, pal().text, 0.08);
                glow(dc, key, over == Some(a) || POWER_MENU.get(), rc, base, lit, sc(8));
                SelectObject(dc, f_glyph);
                text(dc, "\u{E7E8}", rc, pal().text, DT_CENTER);
            }
            // the question after a choice: the red button does it (red even at rest), the other leaves it
            Act::PowerGo(p) => {
                let rest = mix(base, BAD, 0.45);
                fill(dc, rc, rest, sc(8));
                glow(dc, key, over == Some(a), rc, rest, BAD, sc(8));
                SelectObject(dc, f_small);
                text(dc, crate::power_verb(p), rc, pal().text, DT_CENTER);
            }
            Act::PowerNo => {
                let rest = mix(base, pal().text, 0.06);
                fill(dc, rc, rest, sc(8));
                glow(dc, key, over == Some(a), rc, rest, mix(base, pal().text, 0.12), sc(8));
                SelectObject(dc, f_small);
                text(dc, crate::power_cancel(), rc, pal().text, DT_CENTER);
            }
            _ => {}
        }
    }
    let note = NOTE.with_borrow(|n| n.clone());
    if let Some(line) = foot_line(CONFIRM.get(), &note) {
        SelectObject(dc, f_small);
        let room = if asks_power() { MARGIN + 246 } else { MARGIN + 48 }; // what the buttons take
        text(dc, &line, r(HEAD_X, h - 47, w - room, h - 9), if asks_power() { pal().text } else { pal().dim }, DT_LEFT);
        return;
    }
    account(dc, w, h, f_txt, over);
    if i18n::style::atmos::current().is_some() && i18n::style::atmos::config().scenery {
        i18n::style::atmos::scene(dc, sc(w - MARGIN - 48 - 98), sc(h - 45), sc(90), sc(33)); // in the free room before the button
    }
}

/// What stands in the account's place: the power question, else a note.
fn foot_line(confirm: i32, note: &str) -> Option<String> {
    match confirm {
        p @ 0..=6 => Some(crate::power_question(p as u8).to_string()),
        _ => (!note.is_empty()).then(|| note.to_string()),
    }
}

/// The choices of the power button, over everything else.
pub(super) unsafe fn draw_power_menu(dc: HDC, w: i32, h: i32, f_glyph: HFONT, f_txt: HFONT, over: Option<Act>) {
    let order = power_order();
    if !POWER_MENU.get() || asks_power() || order.is_empty() {
        return;
    }
    let menu = power_menu(w, h, order.len());
    winrust_common::dwrite::flush_text_frame(); // what is under the menu first
    let base = if style().light() { pal().bg } else { mix(pal().bg, pal().text, 0.05) };
    fill_alpha(dc, RECT { left: menu.left - sc(3), top: menu.top, right: menu.right + sc(3), bottom: menu.bottom + sc(5) }, 0x3000_0000, sc(12));
    surface(dc, menu, base, sc(10));
    for (i, &p) in order.iter().enumerate() {
        let rc = power_row(menu, i);
        glow(dc, 1_009_960 + i as i32, over == Some(Act::Power(p)), rc, base, mix(base, pal().text, 0.08), sc(6));
        SelectObject(dc, f_glyph);
        text(dc, power_face(p).0, RECT { left: rc.left + sc(6), right: rc.left + sc(38), ..rc }, pal().text, DT_CENTER);
        SelectObject(dc, f_txt);
        text(dc, crate::power_verb(p), RECT { left: rc.left + sc(44), right: rc.right - sc(8), ..rc }, pal().text, DT_LEFT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_comes_before_a_note_and_the_account_shows_without_either() {
        for p in 0..=6 {
            assert_eq!(foot_line(p, "note").as_deref(), Some(crate::power_question(p as u8)));
        }
        assert_eq!(foot_line(-1, "note").as_deref(), Some("note"));
        assert_eq!(foot_line(-1, ""), None);
    }
}
