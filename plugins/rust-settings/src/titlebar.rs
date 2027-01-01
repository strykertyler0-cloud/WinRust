//! rust-settings: the top of the window: the back arrow, the program's name and the title of the page, which names the pages
//! above it too ("System > Display"); each of those opens on a click.

use super::*;
use std::cell::RefCell;

thread_local! {
    /// Where the names above the page were drawn last, by their level.
    static LINKS: RefCell<Vec<RECT>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn back_rect(dpi: i32) -> RECT {
    let p = |v: i32| v * dpi / 96;
    RECT { left: p(4), top: p(8), right: p(44), bottom: p(40) }
}

/// Whether the arrow leads anywhere.
pub(super) fn can_go_back(a: &App) -> bool {
    !a.back.is_empty() || in_subview(a)
}

/// The page shows something of its own that closes first.
pub(super) fn in_subview(a: &App) -> bool {
    match a.page {
        BT_PAGE => bt::picker_open(),
        SECURITY_PAGE => !security::is_home(),
        TOPBAR_PAGE => !topbar_opts::is_home(),
        _ => false,
    }
}

/// The page and those above it, the topmost first.
pub(super) fn chain(page: usize) -> Vec<usize> {
    let mut list = vec![page];
    while let Some(up) = tree::parent(list[0]) {
        list.insert(0, up);
    }
    list
}

/// The parts of the title.
fn trail(a: &App) -> Vec<String> {
    let mut list: Vec<String> = chain(a.page).into_iter().map(|p| title_of(p).to_string()).collect();
    match a.page {
        SECURITY_PAGE => list.extend(security::trail()),
        TOPBAR_PAGE => list.extend(topbar_opts::views::trail()),
        _ => {}
    }
    list
}

/// The level of the name under (x, y) (device px); the last one is the page itself and leads nowhere.
pub(super) fn link_at(x: i32, y: i32) -> Option<usize> {
    LINKS.with_borrow(|l| l.iter().position(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom))
}

/// Opens the page (or the part of a page) of level `k` in the title.
pub(super) unsafe fn open_level(hwnd: HWND, k: usize) {
    let pages = chain(APP.with_borrow(|a| a.page));
    unsafe {
        if k + 1 < pages.len() {
            return open_page(hwnd, pages[k]);
        }
        // a part of the page: close the ones below it
        for _ in 0..8 {
            if APP.with_borrow(|a| trail(a).len()) <= k + 1 || !close_subview(hwnd) { break; }
        }
    }
}

pub(super) unsafe fn paint(mem: HDC, a: &App, t: &Theme, cw: i32, ink: &mut Ink) {
    let p = |v: i32| v * a.dpi / 96;
    let rd = |v: i32| if t.square { 0 } else { p(v) };
    let (l, r) = col(cw, a.dpi);
    let (back, can, lit) = (back_rect(a.dpi), can_go_back(a), fx::FX.with_borrow_mut(|f| f.back()));
    unsafe {
        if can && lit > 0.0 {
            glass::with_canvas(mem, |g| glass::fill_rounded_on(g, back, t.fg, 0.07 * lit, rd(8)));
        }
        ink.icon(16.0, "\u{E72B}", back, if can { t.fg } else { mix(t.bg, t.fg, 0.36) }, DT_CENTER);
        if a.page != HOME_PAGE || cw > p(700) {
            ink.body(SMALL, tr!("rust_settings.settings"), RECT { left: p(50), top: back.top, right: p(130), bottom: back.bottom }, t.fg, DT_LEFT);
        }
        let mut right = r;
        if a.page == APPS_PAGE {
            let (box_r, ed) = search_rect(cw, a.dpi);
            right = box_r.left - p(12);
            searchbox::pill(mem, ink, a, t, box_r, !a.app_query.is_empty(), rd(8));
            if a.app_query.is_empty() && GetDlgItem(MAIN.load(std::sync::atomic::Ordering::Relaxed) as HWND, APP_SEARCH).is_null() {
                ink.body(BODY, tr!("rust_settings.search_apps"), ed, t.dim, DT_LEFT);
            }
        }
        let names = trail(a);
        if t.themed && winrust_common::style::atmos::config().scenery && a.page != APPS_PAGE {
            let whole: i32 = names.iter().map(|n| text_width(mem, a.fonts[1], n) + p(34)).sum();
            if let Some(art) = landscape(cw, a.dpi, l, right, whole) {
                winrust_common::style::atmos::scene(mem, art.left, art.top, art.right - art.left, art.bottom - art.top);
                right = right.min(art.left - p(12));
            }
        }
        let mut links = Vec::new();
        let (mut x, last) = (l, names.len() - 1);
        for (i, name) in names.iter().enumerate() {
            let w = text_width(mem, a.fonts[1], name);
            let at = RECT { left: x, top: p(54), right: (x + w + p(2)).min(right), bottom: p(98) };
            let hot = a.crumb == Some(i) && i < last;
            ink.bold(TITLE, name, at, if i == last || hot { t.fg } else { t.dim }, DT_LEFT);
            if i < last {
                links.push(at);
                ink.icon(14.0, "\u{E76C}", RECT { left: at.right + p(6), right: at.right + p(28), top: at.top + p(3), ..at }, t.dim, DT_CENTER);
            }
            x = at.right + p(34);
        }
        LINKS.set(links);
    }
}

/// The content column determines whether the illustration fits. Anchor the
/// actual bitmap to the client edge, below the caption buttons on all widths.
fn landscape(cw: i32, dpi: i32, left: i32, column_end: i32, title: i32) -> Option<RECT> {
    let p = |v: i32| v * dpi / 96;
    let available = column_end - left - title.max(p(226)) - p(16);
    let width = available.min(p(61) * 120 / 44);
    if width < p(120) { return None; }
    let height = (width * 44 + 60) / 120;
    let bottom = p(HEAD) - 1;
    Some(RECT { left: cw - width, top: bottom - height, right: cw, bottom })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_reaches_the_client_edge_without_stretching_or_covering_the_caption() {
        for dpi in [96, 110, 120, 144, 168, 192, 240] {
            for cw in [860, 1024, 1153, 1400, 1920, 3440].map(|w| w * dpi / 96) {
                let (l, r) = col(cw, dpi);
                let title = 220 * dpi / 96;
                let art = landscape(cw, dpi, l, r, title).unwrap();
                assert_eq!(art.right, cw);
                assert_eq!(art.bottom, HEAD * dpi / 96 - 1);
                assert!(art.top >= 37 * dpi / 96);
                let error = (art.right - art.left) * 44 - (art.bottom - art.top) * 120;
                assert!(error.abs() <= 60); // at most half a device pixel in height
                assert!(landscape(cw, dpi, l, r, r - l).is_none());
            }
        }
    }

    #[test]
    fn a_page_is_named_with_the_ones_above_it() {
        assert_eq!(chain(0), [SYSTEM_PAGE, 0]);
        assert_eq!(chain(HOME_PAGE), [HOME_PAGE]);
        assert_eq!(chain(MENU_PAGE), [PERSONAL_PAGE, MENU_PAGE]);
    }
}
