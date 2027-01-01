//! One frame of the window: the picture behind, the page, the title bar, the sidebar, the caption buttons and what floats on top.

use super::cache::SURFACE;
use super::popups::{paint_bar, paint_pick};
use super::rows::paint_rows;
use super::*;
use std::cell::Cell;

thread_local! {
    // Only a complete, stationary frame can be reused across sidebar hovers.
    static STILL: Cell<Option<(i32, i32, i32)>> = const { Cell::new(None) };
    // A scroll can retain the header and sidebar once they have settled.
    static SCROLL: Cell<Option<ScrollArea>> = const { Cell::new(None) };
    static SCROLL_DIRTY: Cell<bool> = const { Cell::new(false) };
    static NAV_DIRTY: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn forget_frame() { wheel::reset(); STILL.set(None); SCROLL.set(None); super::same::forget_look(); }
/// The window shows a finished frame and nothing was reported to have changed since.
pub(super) fn settled() -> bool { STILL.get().is_some() }

pub(crate) unsafe fn invalidate_scroll(hwnd: HWND) {
    if let Some((w, h, dpi)) = STILL.get() && !NAV_DIRTY.get() {
        let rows = APP.with_borrow(|a| a.dpi == dpi && a.page != HOME_PAGE && can_reuse(a));
        if rows { SCROLL.set(ScrollArea::new(w, h, dpi)); }
    }
    if SCROLL.get().is_some() { SCROLL_DIRTY.set(true); }
    unsafe { ScrollArea::invalidate(hwnd, SCROLL.get()); }
}

fn can_reuse(a: &App) -> bool {
    if a.pick.is_some() || a.drag.is_some() || a.arr.is_some() || a.thumb.is_some()
        || a.pending != 0 || a.prompt.is_some() || a.edit != 0 || searchbox::listing(a) || a.msg.is_some() || a.connecting.is_some() {
        return false;
    }
    // The clock and island previews read the current time while painting.
    a.page != TOPBAR_PAGE || !a.pages.get(a.page).is_some_and(|page| {
        page.rows.iter().any(|row| matches!(row, Row::BarPreview(0 | 1, _)))
    })
}

pub(crate) unsafe fn invalidate_sidebar(hwnd: HWND, rc: RECT) {
    let dpi = APP.with_borrow(|a| a.dpi);
    if STILL.get() == Some((rc.right, rc.bottom, dpi)) {
        let side = RECT { right: SIDE * dpi / 96, ..rc };
        NAV_DIRTY.set(true);
        unsafe { InvalidateRect(hwnd, &side, 0); }
    } else {
        unsafe { InvalidateRect(hwnd, null(), 0); }
    }
}

// Windows merges invalidations. A wider update must also paint the page.
fn sidebar_only(update: RECT, rc: RECT, dpi: i32, still: Option<(i32, i32, i32)>) -> bool {
    still == Some((rc.right, rc.bottom, dpi)) && update.left == 0 && update.top == 0
        && update.right == SIDE * dpi / 96 && update.right < rc.right && update.bottom == rc.bottom
}

unsafe fn paint_sidebar(dc: HDC, rc: RECT, update: RECT) -> bool {
    let dpi = APP.with_borrow(|a| a.dpi);
    if !sidebar_only(update, rc, dpi, STILL.get()) { return false; }
    let Some((bmp, _, _)) = SURFACE.get().filter(|&(b, w, h)| !b.is_null() && (w, h) == (rc.right, rc.bottom)) else { return false };
    unsafe {
        let mem = CreateCompatibleDC(dc);
        if mem.is_null() { return false; }
        let old = SelectObject(mem, bmp);
        if old.is_null() { DeleteDC(mem); return false; }
        // Restrict both the cached backdrop copy and DirectWrite's BindDC.
        let clipped = IntersectClipRect(mem, 0, 0, update.right, update.bottom) > 1;
        if clipped {
            let t = theme();
            glass::backdrop(mem, rc.right, rc.bottom, &t, dpi);
            APP.with_borrow(|a| {
                let mut ink = Ink::new(update, 1.0);
                titlebar::paint(mem, a, &t, rc.right, &mut ink);
                sidebar::paint(mem, a, &t, rc.bottom, &mut ink);
                ink.flush(mem, update, a);
            });
        }
        let copied = clipped && BitBlt(dc, 0, 0, update.right, update.bottom, mem, 0, 0, SRCCOPY) != 0;
        SelectObject(mem, old);
        DeleteDC(mem);
        copied
    }
}

pub(crate) unsafe fn paint(hwnd: HWND) {
    unsafe {
        let nav_dirty = NAV_DIRTY.replace(false);
        let scroll_dirty = SCROLL_DIRTY.replace(false);
        // A message can invalidate retained pixels before BeginPaint clips the DC.
        let stale = (nav_dirty && STILL.get().is_none()) || (scroll_dirty && SCROLL.get().is_none());
        if stale { InvalidateRect(hwnd, null(), 0); }
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        GetClientRect(hwnd, &mut rc);
        let (cw, ch) = (rc.right, rc.bottom);
        if cw <= 0 || ch <= 0 || IsIconic(hwnd) != 0 {
            forget_frame();
            EndPaint(hwnd, &ps);
            frame::set_animating(hwnd, 60, false);
            return;
        }
        if nav_dirty && paint_sidebar(dc, rc, ps.rcPaint) {
            EndPaint(hwnd, &ps);
            return;
        }
        let band = SCROLL.get().filter(|b| scroll_dirty && b.matches(rc, ps.rcPaint));
        STILL.set(None);
        if band.is_none() { SCROLL.set(None); }
        let (hz, copied) = render(hwnd, dc, rc, IsZoomed(hwnd) != 0, band);
        EndPaint(hwnd, &ps);
        let moving = fx::FX.with_borrow(|f| f.moving());
        frame::set_animating(hwnd, hz, moving);
        if !copied { wheel::reset(); }
        if !moving || !copied { SCROLL.set(None); }
        if !moving {
            fx::FX.with_borrow_mut(|f| f.idle());
            APP.with_borrow(|a| {
                if copied && can_reuse(a) { STILL.set(Some((cw, ch, a.dpi))); }
            });
        }
    }
}

unsafe fn render(hwnd: HWND, dc: HDC, rc: RECT, zoomed: bool, band: Option<ScrollArea>) -> (u32, bool) {
    unsafe {
        refresh_fonts();
        let (cw, ch) = (rc.right, rc.bottom);
        let mem = CreateCompatibleDC(dc);
        let bmp = SURFACE.with(|c| match c.get() {
            Some((bmp, w, h)) if !bmp.is_null() && (w, h) == (cw, ch) => bmp,
            _ => {
                if let Some((old, ..)) = c.get() {
                    DeleteObject(old as _);
                }
                let bmp = glass::dib(dc, cw.max(1), ch.max(1)).map_or(null_mut(), |b| b.0);
                c.set(Some((bmp, cw, ch)));
                bmp
            }
        });
        let old = if mem.is_null() || bmp.is_null() { null_mut() } else { SelectObject(mem, bmp) };
        if old.is_null() {
            if !mem.is_null() { DeleteDC(mem); }
            shape(dc, rc, theme().bg, 0);
            return (60, false);
        }
        let t = super::same::painting(theme(), band.is_none());
        let hz = frame::display_refresh_hz(hwnd);
        fx::FX.with_borrow_mut(|f| f.begin(hz));
        let typing = !GetDlgItem(hwnd, searchbox::NAV_SEARCH).is_null();
        APP.with_borrow(|a| {
            let p = |v: i32| v * a.dpi / 96;
            let band = band.filter(|b| b.clip(mem));
            let view = RECT { left: p(SIDE) + 1, top: p(HEAD), right: cw, bottom: ch };
            let max = view_max(a, cw, ch);
            let target = a.scroll.min(max);
            let (scroll, come) = fx::FX.with_borrow_mut(|f| (f.scroll(p(target)), fx::ease_out(f.appear())));
            // the view comes in a little from below; no highlight while the rows move under the pointer
            let hover = a.hover.filter(|_| scroll == p(target));
            let scroll = scroll - ((1.0 - come) * p(14) as f32) as i32;
            // The backdrop is stationary. Only cached transparent rows move.
            glass::backdrop(mem, cw, ch, &t, a.dpi);
            let scrolling = come == 1.0 && scroll != p(target) && a.page != HOME_PAGE && can_reuse(a);
            if scrolling && band.is_none() {
                SCROLL.set(ScrollArea::new(cw, ch, a.dpi));
            }
            let cached = scrolling && band.is_some_and(|b| wheel::composite(mem, b, a, scroll, t));
            if !cached { wheel::reset(); }
            let mut ink = Ink::new(view, come);
            let saved = SaveDC(mem);
            IntersectClipRect(mem, view.left, view.top, view.right, view.bottom);
            if !cached {
                paint_rows(mem, a, t, view, scroll, hover, &mut ink);
                keys::paint(mem, a, &t, cw, scroll);
            }
            RestoreDC(mem, saved);
            if band.is_none() {
                glass::fade(mem, view, 1.0 - come);
                (ink.clip, ink.alpha) = (rc, 1.0);
                titlebar::paint(mem, a, &t, cw, &mut ink);
                sidebar::paint(mem, a, &t, ch, &mut ink);
            }
            let shown = if scroll == p(target) || a.thumb.is_some() { target } else { (scroll.max(0) as i64 * 96 / a.dpi.max(1) as i64) as i32 };
            if let Some(r) = chrome::thumb(shown, max, cw, ch, a.dpi) {
                let k = if a.thumb.is_some() { 0.5 } else { 0.25 };
                glass::with_canvas(mem, |g| glass::fill_rounded_on(g, r, t.fg, k, if t.square { 0 } else { r.right - r.left }));
            }
            if cached { return; }
            // BindDC copies its entire bounds. Only the content column contains moving text.
            if let Some(b) = band { return ink.flush(mem, b.rows, a); }
            chrome::paint_buttons(mem, a, &t, cw, zoomed, &mut ink);
            searchbox::paint(mem, a, &t, cw, typing, &mut ink);
            ink.flush(mem, rc, a);
            paint_bar(mem, a, &t, cw, ch);
            paint_pick(mem, a, &t, cw, ch);
            searchbox::paint_list(mem, a, &t, cw);
        });
        let r = band.map_or(rc, |b| b.damage);
        let copied = BitBlt(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, mem, r.left, r.top, SRCCOPY) != 0;
        SelectObject(mem, old);
        DeleteDC(mem);
        (hz, copied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_damage_excludes_stationary_chrome_and_stops_on_a_wider_update() {
        for (w, h, dpi) in [(1050, 756, 96), (1920, 1080, 96), (3840, 2160, 144)] {
            let rc = RECT { right: w, bottom: h, ..RECT::default() };
            let b = ScrollArea::new(w, h, dpi).unwrap();
            let (left, right) = col(w, dpi);
            assert!(b.rows.left > SIDE * dpi / 96 && b.rows.left < left && b.rows.right > right);
            assert_eq!((b.damage.top, b.damage.right, b.damage.bottom), (HEAD * dpi / 96, w, h));
            assert!(b.matches(rc, b.damage));
            assert!(!b.matches(rc, rc));
            assert!(!b.matches(RECT { bottom: h + 1, ..rc }, b.damage));
            SCROLL.set(Some(b));
            stale();
            assert!(SCROLL.get().is_none());
        }
    }

    #[test]
    fn sidebar_needs_a_matching_frame_and_no_page_damage() {
        let rc = RECT { left: 0, top: 0, right: 1280, bottom: 900 };
        let side = RECT { right: SIDE * 144 / 96, ..rc };
        let still = Some((1280, 900, 144));
        assert!(sidebar_only(side, rc, 144, still));
        assert!(!sidebar_only(rc, rc, 144, still));
        assert!(!sidebar_only(RECT { right: side.right + 1, ..side }, rc, 144, still));
        assert!(!sidebar_only(side, RECT { right: 1400, ..rc }, 144, still));
        assert!(!sidebar_only(side, rc, 120, still));
        STILL.set(still);
        stale();
        assert!(!sidebar_only(side, rc, 144, STILL.get()));
    }

    #[test]
    fn a_refresh_paints_unless_the_finished_frame_is_still_true() {
        let row = || Row::Info("Memory".into(), "32 GB".into());
        let painted = || { super::super::same::painting(theme(), true); STILL.set(Some((1280, 900, 96))); };
        APP.with_borrow_mut(|a| (a.page, a.pages) = (0, vec![Page { title: String::new(), rows: vec![row()] }]));
        painted();
        assert!(page_unchanged(None, None) && page_unchanged(Some(&[row()]), None));
        assert!(!page_unchanged(Some(&[]), None));
        APP.with_borrow_mut(|a| a.nav_query = "mem".into());
        assert!(!page_unchanged(None, None), "a search lists the rows of every page");
        APP.with_borrow_mut(|a| a.nav_query.clear());
        stale();
        STILL.set(Some((1280, 900, 96)));
        assert!(!page_unchanged(None, None));
        painted();
        assert!(page_unchanged(None, None));
    }

    #[test]
    fn prompts_countdowns_and_live_clocks_keep_the_full_paint_path() {
        let mut a = App { page: TOPBAR_PAGE, ..App::default() };
        a.pages.resize_with(TOPBAR_PAGE + 1, || Page { title: String::new(), rows: Vec::new() });
        for kind in [0, 1] {
            a.pages[TOPBAR_PAGE].rows = vec![Row::BarPreview(kind, 0), Row::BarPreview(kind, 1)];
            assert!(!can_reuse(&a));
        }
        a.page = 0;
        assert!(can_reuse(&a));
        a.prompt = Some(Prompt::Ssid);
        assert!(!can_reuse(&a));
        a.prompt = None;
        a.pending = 1;
        assert!(!can_reuse(&a));
        a.pending = 0;
        a.thumb = Some(0);
        assert!(!can_reuse(&a));
    }
}

#[cfg(test)]
#[path = "compare_background.rs"]
mod compare_background;
