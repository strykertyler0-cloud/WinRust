//! The keyboard on what the page shows: Tab and Shift+Tab, or Down and Up, walk through the rows that do something, Enter or Space
//! presses the one with the frame, Left and Right move its slider.

use super::*;

/// The item Tab stands on. The pointer takes over as soon as it lights another one.
fn stand(a: &App) -> Option<usize> {
    a.keyed.filter(|_| a.keyed == a.hover)
}

/// The rows Tab stops at. The pictures (displays, styles, colours) are for the mouse.
pub(super) fn acts(row: &Row) -> bool {
    match row {
        Row::Hint(inner, _) | Row::Sub(inner) => acts(inner),
        Row::Cycle(..) => true,
        Row::Toggle { .. } | Row::Slider(..) | Row::Item(..) | Row::Adapter(..) | Row::Switch(..) | Row::Wifi(..) | Row::Menu(_) | Row::Optional(..) => true,
        Row::Detail(d) => matches!(d, menu::Detail::File { .. }),
        Row::Info(..) | Row::Progress(..) | Row::Arrange(_) | Row::Header(_) | Row::State(..) | Row::Styles(_) | Row::Walls(..) | Row::Swatches(_) | Row::Preview(_) | Row::BarPreview(..) | Row::BarPosition(_) | Row::PowerOrder | Row::BarMenuItem(..) | Row::CtxMenuItem(..) | Row::Hero(..) | Row::Title(..) | Row::Aside => false,
    }
}

/// The items of the view on screen, by their index.
fn stops(a: &App) -> Vec<usize> {
    a.pages.get(a.page).map_or(vec![], |p| p.rows.iter().enumerate().filter(|(_, r)| acts(r)).map(|(i, _)| i).collect())
}

/// The next stop after `from` (before it when `back`), round the ends; the first or the last one from nowhere.
fn step(stops: &[usize], from: Option<usize>, back: bool) -> Option<usize> {
    let next = match from {
        Some(f) if back => stops.iter().rev().find(|&&i| i < f),
        Some(f) => stops.iter().find(|&&i| i > f),
        None => None,
    };
    next.or(if back { stops.last() } else { stops.first() }).copied()
}

/// Where item `i` is in a view scrolled by `scroll` (device px).
fn place(a: &App, cw: i32, i: usize, scroll: i32) -> Option<RECT> {
    row_rect(a, cw, i, scroll)
}

/// The scroll (logical px) that shows what lies from `top` to `bottom` of the page in a window `h` high, moving the least.
fn reveal(scroll: i32, top: i32, bottom: i32, h: i32) -> i32 {
    scroll.max(bottom + 12 - h).min(top - HEAD - 12).max(0)
}

/// The frame of the item Tab stands on.
pub(super) unsafe fn paint(mem: HDC, a: &App, t: &Theme, cw: i32, scroll: i32) {
    let Some(r) = stand(a).and_then(|i| place(a, cw, i, scroll)) else { return };
    let d = if t.square { 0 } else { 8 * a.dpi / 96 };
    unsafe { glass::with_canvas(mem, |g| glass::outline(g, r, t.fg, 1.0, 2.0, d)) };
}

/// A key of the page; false when it means nothing here.
pub(super) unsafe fn press(hwnd: HWND, k: VIRTUAL_KEY) -> bool {
    unsafe {
        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rc);
        let back = k == VK_UP || k == VK_TAB && GetKeyState(VK_SHIFT as i32) < 0;
        let at = APP.with_borrow_mut(|a| {
            if a.pick.is_some() || a.prompt.is_some() {
                return None;
            }
            let i = if matches!(k, VK_TAB | VK_UP | VK_DOWN) { step(&stops(a), a.hover, back) } else { stand(a) }?;
            let r = place(a, rc.right, i, 0)?;
            let log = |v: i32| v * 96 / a.dpi.max(1);
            a.scroll = reveal(a.scroll, log(r.top), log(r.bottom), log(rc.bottom)).min(view_max(a, rc.right, rc.bottom));
            (a.hover, a.keyed) = (Some(i), Some(i));
            let dial = a.pages.get(a.page).and_then(|p| p.rows.get(i)).and_then(|r| if let Row::Slider(_, d, ..) = plain(r) { Some(*d) } else { None });
            Some((dial, place(a, rc.right, i, a.scroll * a.dpi / 96)?))
        });
        let Some((dial, r)) = at else { return false };
        let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        match (k, dial) {
            (VK_LEFT | VK_RIGHT, Some(dial)) => {
                if let Some(v) = dial.level() {
                    dial.set((v + if k == VK_LEFT { -0.05 } else { 0.05 }).clamp(0.0, 1.0), false);
                    stale();
                }
            }
            (VK_RETURN | VK_SPACE, None) => _ = on_lbuttondown(hwnd, (y << 16 | x & 0xFFFF) as isize),
            _ => {}
        }
        InvalidateRect(hwnd, null(), 0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_goes_round_the_rows_that_act() {
        let s = [1, 2, 5];
        assert_eq!([None, Some(1), Some(3), Some(5)].map(|f| step(&s, f, false)), [Some(1), Some(2), Some(5), Some(1)]);
        assert_eq!([None, Some(5), Some(3), Some(1)].map(|f| step(&s, f, true)), [Some(5), Some(2), Some(2), Some(5)]);
        assert_eq!(step(&[], Some(3), false), None);
    }

    #[test]
    fn the_page_scrolls_only_as_far_as_the_row_needs() {
        assert_eq!(reveal(0, 200, 250, 600), 0); // on screen
        assert_eq!(reveal(0, 700, 750, 600), 162); // below
        assert_eq!(reveal(300, 200, 250, 600), 200 - HEAD - 12); // above, under the title
        assert_eq!(reveal(300, 106, 150, 600), 0);
    }
}
