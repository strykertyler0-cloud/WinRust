//! rust-settings: the sidebar. The signed-in user (opens Accounts) and the categories of the pages, as in Windows' Settings.

use super::*;

const USER: (i32, i32) = (57, 117); // top and bottom of the user's tile
const PICTURE: i32 = 60;
pub(super) const NAV_TOP: i32 = 141;
const NAV_STEP: i32 = 40;
const NAV_H: i32 = 36;
const LEFT: i32 = 16;
const RIGHT: i32 = SIDE - 4;

/// What the pointer is over in the sidebar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Nav {
    User,
    Page(usize),
}

/// The categories this PC has something for.
pub(super) fn entries() -> Vec<usize> {
    tree::SIDEBAR.into_iter().filter(|&p| page_visible(p)).collect()
}

/// The most the list can be scrolled in a window `h` (logical px) high.
pub(super) fn max_scroll(n: usize, h: i32) -> i32 {
    (NAV_TOP + n as i32 * NAV_STEP + 8 - h).max(0)
}

/// Where line `i` is (device px).
fn line(i: usize, scroll: i32, dpi: i32) -> RECT {
    let p = |v: i32| v * dpi / 96;
    let top = p(NAV_TOP + i as i32 * NAV_STEP - scroll);
    RECT { left: p(LEFT), top, right: p(RIGHT), bottom: top + p(NAV_H) }
}

/// What is under (x, y) (device px).
pub(super) fn at(a: &App, x: i32, y: i32) -> Option<Nav> {
    let p = |v: i32| v * a.dpi / 96;
    if x < p(LEFT) || x >= p(RIGHT) {
        return None;
    }
    if y >= p(USER.0) && y < p(USER.1) {
        return Some(Nav::User);
    }
    if y < p(NAV_TOP) {
        return None;
    }
    entries().into_iter().enumerate().find(|&(i, _)| { let r = line(i, a.nav_scroll, a.dpi); y >= r.top && y < r.bottom }).map(|(_, page)| Nav::Page(page))
}

/// The colour of a category's icon, like those of Windows' own.
fn tint(page: usize) -> u32 {
    match page {
        HOME_PAGE => rgb(242, 140, 72),
        SYSTEM_PAGE => rgb(70, 190, 240),
        DEVICES_PAGE => rgb(60, 150, 250),
        NETWORK_PAGE => rgb(64, 200, 232),
        PERSONAL_PAGE => rgb(232, 150, 80),
        PROGRAMS_PAGE => rgb(110, 170, 230),
        ACCOUNTS_PAGE => rgb(54, 200, 160),
        TIME_PAGE => rgb(90, 180, 240),
        GAMING_PAGE => rgb(150, 165, 190),
        ACCESS_PAGE => rgb(50, 160, 245),
        PRIVACY_PAGE => rgb(160, 172, 186),
        _ => rgb(56, 170, 235),
    }
}

pub(super) unsafe fn paint(mem: HDC, a: &App, t: &Theme, ch: i32, ink: &mut Ink) {
    let p = |v: i32| v * a.dpi / 96;
    let rd = |v: i32| if t.square { 0 } else { p(v) };
    let (list, current) = (entries(), tree::root(a.page));
    let colour = |page: usize| if t.themed { mix(t.fg, t.accent, 0.22) } else if t.square { t.accent } else if t.light { mix(tint(page), 0, 0.25) } else { tint(page) };
    let user = RECT { left: p(LEFT - 4), top: p(USER.0 - 4), right: p(RIGHT), bottom: p(USER.1 + 4) };
    unsafe {
        glass::with_canvas(mem, |g| {
            if a.nav_hover == Some(Nav::User) {
                glass::fill_rounded_on(g, user, t.fg, 0.05, rd(8));
            }
        });
        draw::avatar(mem, ink, a, t, RECT { left: p(LEFT), top: p(USER.0), right: p(LEFT + PICTURE), bottom: p(USER.0 + PICTURE) });
        let text = RECT { left: p(LEFT + PICTURE + 12), top: p(USER.0 + 12), right: p(RIGHT - 8), bottom: p(USER.0 + 34) };
        ink.bold(BODY, winrust_common::account::display_name(), text, t.fg, DT_LEFT);
        ink.body(SMALL, tr!("rust_settings.local_account"), RECT { top: p(USER.0 + 31), bottom: p(USER.0 + 50), ..text }, t.fg, DT_LEFT);

        let area = RECT { left: 0, top: p(NAV_TOP - 4), right: p(SIDE), bottom: ch };
        let saved = SaveDC(mem);
        IntersectClipRect(mem, area.left, area.top, area.right, area.bottom);
        let whole = ink.clip;
        ink.clip = RECT { left: 0, top: area.top.max(whole.top), right: area.right.min(whole.right), bottom: area.bottom.min(whole.bottom) };
        glass::with_canvas(mem, |g| {
            for (i, &page) in list.iter().enumerate() {
                let r = line(i, a.nav_scroll, a.dpi);
                let (chosen, hot) = (page == current, a.nav_hover == Some(Nav::Page(page)));
                if chosen || hot {
                    glass::fill_rounded_on(g, r, t.fg, if chosen { 0.06 } else { 0.045 }, rd(8));
                }
                if chosen {
                    let mid = (r.top + r.bottom) / 2;
                    glass::fill_rounded_on(g, RECT { left: r.left, top: mid - p(8), right: r.left + p(3), bottom: mid + p(8) }, t.accent, 1.0, rd(3));
                }
            }
        });
        for (i, &page) in list.iter().enumerate() {
            let r = line(i, a.nav_scroll, a.dpi);
            ink.icon(18.0, tree::NODES[page].glyph, RECT { left: r.left + p(8), right: r.left + p(32), ..r }, colour(page), DT_CENTER);
            ink.body(BODY, title_of(page), RECT { left: r.left + p(44), right: r.right - p(8), ..r }, t.fg, DT_LEFT);
        }
        ink.clip = whole;
        RestoreDC(mem, saved);
    }
}

/// The green of "all is well" as text: darker on a light background.
pub(super) fn good(t: &Theme) -> u32 {
    if t.themed { t.good } else if t.light { rgb(20, 128, 54) } else { mix(winrust_common::style::GOOD, rgb(255, 255, 255), 0.25) }
}

/// The yellow of "look at this", on a light background the amber that shows there.
pub(super) fn warn(t: &Theme) -> u32 {
    if t.light { rgb(176, 104, 0) } else { t.warn }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_answers_where_it_is_drawn_at_every_scale() {
        for dpi in [96, 120, 144, 192] {
            let a = App { dpi, ..App::default() };
            for (i, page) in entries().into_iter().enumerate() {
                let r = line(i, 0, dpi);
                assert_eq!(at(&a, (r.left + r.right) / 2, (r.top + r.bottom) / 2), Some(Nav::Page(page)));
                assert!(r.right < SIDE * dpi / 96);
            }
            assert_eq!(at(&a, 40 * dpi / 96, 80 * dpi / 96), Some(Nav::User));
            assert_eq!(at(&a, SIDE * dpi / 96, 300 * dpi / 96), None);
        }
    }

    #[test]
    fn a_short_window_scrolls_to_the_last_line() {
        let n = entries().len();
        assert_eq!(max_scroll(n, 2000), 0);
        let max = max_scroll(n, 480);
        assert!(line(n - 1, max, 96).bottom <= 480);
    }
}
