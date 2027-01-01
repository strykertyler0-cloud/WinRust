//! rust-settings: clicks, navigation and running commands.
//! (split out of main.rs; shares its items through `super::*`).

use super::*;

pub(super) static MAIN: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Whether `x` is over the column the rows are drawn in: the sidebar and the margins are not rows.
fn over_rows(cw: i32, dpi: i32, x: i32) -> bool {
    let (l, r) = col(cw, dpi);
    x >= l && x < r
}

/// The row under client y (device px), None above the rows or past the last one.
pub(super) fn row_at_scrolled(a: &App, cw: i32, x: i32, y: i32) -> Option<usize> {
    let p = |v: i32| (v as f64 * (a.dpi as f64 / 96.0)) as i32;
    if y < p(HEAD) || !over_rows(cw, a.dpi, x) {
        return None;
    }
    row_at_point(&a.pages.get(a.page)?.rows, (x, y), col(cw, a.dpi), p(ROWS_TOP), p(a.scroll), &p)
}

/// Where row `i` is on screen (device px).
pub(super) fn row_rect(a: &App, cw: i32, i: usize, scroll: i32) -> Option<RECT> {
    let p = |v: i32| (v as f64 * (a.dpi as f64 / 96.0)) as i32;
    let rows = &a.pages.get(a.page)?.rows;
    let (l, r) = col(cw, a.dpi);
    let (left, right) = row_x(rows, i, l, r, p(COLUMN_GAP));
    let top = p(ROWS_TOP + row_top(rows, i)) - scroll;
    Some(RECT { left, top, right, bottom: top + p(row_height(rows.get(i)?)) })
}

pub(super) fn click(x: i32, y: i32, cw: i32, ch: i32) -> Option<Act> {
    APP.with_borrow(|a| {
        let p = |v: i32| (v as f64 * (a.dpi as f64 / 96.0)) as i32;
        let within = |r: RECT| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
        if let Some(act) = searchbox::at(a, cw, x, y) {
            return Some(act);
        }
        if within(back_rect(a.dpi)) {
            return can_go_back(a).then_some(Act::Back);
        }
        if x < p(SIDE) {
            return sidebar::at(a, x, y).map(Act::Nav);
        }
        if let Some(k) = titlebar::link_at(x, y) {
            return Some(Act::Up(k));
        }
        if chrome::on_track(a, cw, x, y) && view_max(a, cw, ch) > 0 {
            return Some(Act::Track(y));
        }
        let rows = &a.pages.get(a.page)?.rows;
        let idx = row_at_scrolled(a, cw, x, y)?;
        let row = plain(rows.get(idx)?);
        let place = row_rect(a, cw, idx, p(a.scroll))?;
        match row {
            Row::Cycle(_, _, op) if listed(*op) => {
                let mid = (place.top + place.bottom) / 2;
                Some(Act::Pick(*op, idx, RECT { left: place.right - p(196), top: mid - p(16), right: place.right - p(16), bottom: mid + p(16) }))
            }
            Row::Cycle(_, _, op) => Some(Act::Do(*op)),
            Row::Slider(_, src, ..) => {
                let (l, r) = track_in(place.left, place.right, a.dpi);
                (x >= l - p(12) && x <= r + p(12)).then_some(Act::Slide(*src, x, l, r))
            }
            Row::Item(_, _, Cmd::BtDevice(id)) if x >= place.right - p(PAD + SIDE_BTN + 6) => Some(Act::Cmd(Cmd::BtRemove(id.clone()))),
            Row::Item(_, _, cmd) => Some(Act::Cmd(cmd.clone())),
            Row::Arrange(_) => Some(Act::Arr(x, y)),
            Row::Styles(k) => Some(Act::Gallery(x, place.left, place.right, *k)),
            Row::Walls(line, half) => {
                let c = look::column(x, place.left, place.right, live::PER_LINE)?;
                let v = line.get(c)?;
                let bin = live::in_own(&v.path) && live::remove_hit(place, *half, c, x, y, a.dpi);
                Some(Act::Cmd(if bin { Cmd::RemoveVideo(v.path.clone()) } else { Cmd::Video(v.clone()) }))
            }
            Row::Swatches(_) => Some(Act::Swatch(x)),
            Row::Preview(_) | Row::BarPreview(..) => None,
            Row::BarPosition(_) => Some(Act::BarPos(x)),
            Row::PowerOrder => Some(Act::PowerPill(x)),
            Row::BarMenuItem(ci, _, first) => Some(Act::BarMenuChip(*ci, *first, x)),
            Row::CtxMenuItem(idx, _, first, _, _) => Some(Act::CtxMenuChip(*idx, *first, x)),
            Row::Toggle { key, name, on_when, default, .. } => {
                let on = is_on(sys::dword(HKEY_CURRENT_USER, key, name), *on_when, *default);
                Some(Act::Flip(key, name, if on { 1 - on_when } else { *on_when }))
            }
            Row::Wifi(n, _) => Some(Act::Wifi(n.clone())),
            Row::Menu(e) => menu::click(e, x, cw, a.dpi),
            Row::Detail(d) => menu::click_detail(d),
            Row::Optional(cmd, ..) => Some(Act::Cmd(cmd.clone())),
            Row::Adapter(ad, _) => Some(Act::Adapter(ad.name.clone())),
            Row::Switch(_, _, op) => Some(Act::Do(*op)),
            Row::Hero(Hero::Device | Hero::Home, ..) if within(draw::hero_link(place, a.dpi)) => Some(Act::Cmd(Cmd::ControlApplet("sysdm.cpl"))),
            Row::Hero(Hero::Home, ..) if within(draw::hero_network(place, a.dpi)) => Some(Act::Nav(sidebar::Nav::Page(NETWORK_PAGE))),
            Row::Info(..) | Row::Progress(..) | Row::Header(_) | Row::State(..) | Row::Hint(..) | Row::Sub(_) | Row::Hero(..) | Row::Title(..) | Row::Aside => None,
        }
    })
}

/// Ends the confirmation of a display change: `keep` saves the mode, otherwise the saved one comes back.
pub(super) unsafe fn finish_confirm(hwnd: HWND, keep: bool) {
    unsafe {
        KillTimer(hwnd, 1);
        APP.with_borrow_mut(|a| a.pending = 0);
        if keep {
            display::keep_scale();
        }
        match (keep, display::current()) {
            (true, Some(m)) => {
                display::apply(m, true);
            }
            _ => display::revert(),
        }
        InvalidateRect(hwnd, null(), 0);
    }
}

/// The rows that act on a click (the others open a list, see `choose`).
pub(super) unsafe fn display_or_mute(_hwnd: HWND, op: Op) {
    match op {
        Op::Tweak(id) => if !tweaks::flip(id) { note(tr!("rust_settings.could_not_change").into()) },
        Op::Permission(id) => if !tweaks::flip_allowed(id) { note(tr!("rust_settings.could_not_change").into()) },
        Op::Gallery => look::gallery(None),
        // Outside Normal the theme picker is unavailable. Lead straight to the matching style.
        Op::Appearance(look::Appearance::Theme) => look::gallery(Some(true)),
        Op::Appearance(setting) => setting.apply(None),
        Op::Mute => audio::set_mute(false, !audio::muted(false).unwrap_or(false)),
        Op::MicMute => audio::set_mute(true, !audio::muted(true).unwrap_or(false)),
        Op::Primary => drop(display::make_primary()),
        Op::BarHere => {
            // the topbar reads the list once a second
            if let (Some(key), Some(on)) = (display::selected_key(), bar_here_on()) {
                let _ = winrust_common::bar_displays::set_hidden(&key, on);
            }
            bar_here_changed();
        }
        Op::Hdr => {
            if let Some(on) = display::hdr() {
                display::set_hdr(!on);
            }
        }
        Op::AdaptiveBrightness => {
            if let Some(on) = adaptive_brightness_on() {
                let _ = winrust_common::adaptive_brightness::set(!on);
            }
        }
        Op::Bt => {
            if let Some(on) = bt::state().bt {
                bt::set_bluetooth(!on, ping);
            }
        }
        Op::Air => {
            if let Some(on) = bt::state().air {
                bt::set_airplane(!on, ping);
            }
        }
        Op::Hot => {
            if let Some(on) = hotspot::state().on {
                hotspot::set(!on, ping);
            }
        }
        Op::PictureScreen => backdrop::next(),
        Op::LiveScreen | Op::LiveVolume | Op::LiveSpeed | Op::LiveFit | Op::LivePause => live::change(op),
        Op::DeskColor => wall::pick_color(_hwnd),
        Op::WallpaperLink => wall::link::start(_hwnd),
        Op::FwDomain | Op::FwPrivate | Op::FwPublic | Op::SmartScreen | Op::Pua | Op::EdgeSmartScreen | Op::EdgePua | Op::Cfa | Op::MemoryIntegrity => security::toggle(op),
        Op::HotName => unsafe { open_prompt(_hwnd, Prompt::HotName) },
        Op::HotPass => unsafe { open_prompt(_hwnd, Prompt::HotPass) },
        Op::Proxy => unsafe { open_prompt(_hwnd, Prompt::Proxy(false)) },
        Op::Pac => unsafe { open_prompt(_hwnd, Prompt::Proxy(true)) },
        Op::DnsCustom => unsafe { open_prompt(_hwnd, Prompt::Dns(net::dns::custom_prefill())) },
        Op::IpCustom => unsafe { open_prompt(_hwnd, Prompt::Ipv4(net::ip::manual_prefill())) },
        Op::Night => { winrust_common::night_light::toggle(ext::set_night); }
        Op::NightSchedule => unsafe { open_prompt(_hwnd, Prompt::NightSchedule) },
        Op::BarFlag(id) => topbar_opts::toggle_flag(id),
        Op::ExplorerFlag(id) => explorer_opts::toggle(id),
        Op::Terminal => {
            use winrust_common::terminal;
            let done = if terminal::enabled() {
                terminal::disable()
            } else {
                std::env::current_exe().and_then(|exe| terminal::enable(&exe.to_string_lossy()))
            };
            if let Err(e) = done {
                note(e.to_string());
            }
        }
        Op::Aurora if winrust_common::style::atmos::current().is_some() => note(look::colors::original_hint().into()),
        Op::Aurora => {
            if let Err(e) = glass::set_aurora_enabled(!glass::aurora_enabled()) {
                note(e.to_string());
            } else {
                unsafe { frame(_hwnd) };
            }
        }
        Op::StartList | Op::StartGroups => startmenu_rows::toggle(op, _hwnd),
        _ => {}
    }
}

/// Asks the window (from any thread) to read the page again, and Home with it.
pub(super) fn ping() {
    unsafe { PostMessageW(MAIN.load(std::sync::atomic::Ordering::Relaxed) as HWND, WM_REFRESH, 0, 0) };
}

/// A launch from the dock and a click in Settings should both show the first result, even on a scrolled page.
pub(super) fn find_bluetooth() {
    APP.with_borrow_mut(|a| (a.scroll, a.hover, a.keyed, a.found, a.armed) = (0, None, None, None, None));
    bt::find(ping_page);
}

/// The same for what comes many times and does not show there (a device found nearby).
pub(super) fn ping_page() {
    unsafe { PostMessageW(MAIN.load(std::sync::atomic::Ordering::Relaxed) as HWND, WM_REFRESH, 1, 0) };
}

/// Shows `s` in the bottom bar and reads the page again (from any thread).
pub(super) fn note(s: String) {
    let b = Box::into_raw(Box::new(s));
    if unsafe { PostMessageW(MAIN.load(std::sync::atomic::Ordering::Relaxed) as HWND, WM_NOTE, 0, b as isize) } == 0 {
        drop(unsafe { Box::from_raw(b) });
    }
}


mod commands;
mod nav;

pub(super) use commands::{run_cmd, sync_ui_font_row};
pub(super) use nav::{
    clamp_scroll, close_subview, fill, go_back, goes_back, goto, net_arrived, open_page, poll_page, recent, refresh_page, start_drag, view_max,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_side_margins_are_not_rows() {
        let (cw, dpi) = (940, 96);
        let (l, r) = col(cw, dpi);
        assert!(over_rows(cw, dpi, l) && over_rows(cw, dpi, r - 1), "the row column");
        assert!(!over_rows(cw, dpi, l - 1) && !over_rows(cw, dpi, r), "just outside it");
        assert!(!over_rows(cw, dpi, 0) && !over_rows(cw, dpi, cw - 1), "the sidebar and the scroll thumb");
        // a scaled display keeps the same rule
        let (l, r) = col(1400, 144);
        assert!(over_rows(1400, 144, l) && over_rows(1400, 144, r - 1) && !over_rows(1400, 144, r));
    }
}
