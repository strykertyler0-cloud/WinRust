//! rust-settings: the window's message handlers
//! (one function per arm of `proc`; shares the parent's items through `super::*`).
#![allow(unsafe_op_in_unsafe_fn)] // the arms sat inside an unsafe block

use super::*;

pub(super) unsafe fn on_mousemove(hwnd: HWND, lp: LPARAM) -> LRESULT {
        let (x, y) = ((lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32);
        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rc);
        if let Some((dial, v)) = APP.with_borrow(|a| a.drag.as_ref().map(|d| (d.dial, slider_value(x, d.l, d.r)))) {
            dial.set(v, true);
            stale();
            InvalidateRect(hwnd, null(), 0);
            return 0;
        }
        if APP.with_borrow_mut(|a| {
            chrome::drag_thumb(a, rc.right, rc.bottom, y);
            a.thumb.is_some()
        }) {
            fx::FX.with_borrow_mut(|f| f.jump());
            InvalidateRect(hwnd, null(), 0);
            return 0;
        }
        if APP.with_borrow(|a| a.arr.is_some()) {
            APP.with_borrow_mut(|a| {
                let Some(bx) = arr_box(a, rc.right) else { return };
                let (px, py) = arr_map(&a.layout, bx).desk(x, y);
                if let Some(d) = a.arr.as_mut() {
                    d.cur = (px - d.grab.0, py - d.grab.1);
                    let m = a.layout[d.idx];
                    d.moved |= (d.cur.0 - m.x).abs() + (d.cur.1 - m.y).abs() > 60;
                }
            });
            InvalidateRect(hwnd, null(), 0);
        }
        let mut te = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
        TrackMouseEvent(&mut te);
        let over = APP.with_borrow_mut(|a| {
            let it = pick_item(a, rc.right, rc.bottom, x, y);
            let pk = a.pick.as_mut()?;
            let old = pk.hover;
            pk.hover = it.or(old);
            Some(old != pk.hover)
        });
        if over.is_some() {
            if over == Some(true) {
                InvalidateRect(hwnd, null(), 0);
            }
            return 0; // rows under an open list do not light up
        }
        let (changed, nav_changed, on_back) = APP.with_borrow_mut(|a| {
            let p = |v: i32| v * a.dpi / 96;
            let at = |r: RECT| PtInRect(&r, POINT { x, y }) != 0;
            let hit = searchbox::at(a, rc.right, x, y);
            let free = hit.is_none(); // what lies below the search and its list does not light up
            let nav = if free && x < p(SIDE) { sidebar::at(a, x, y) } else { None };
            let on_track = chrome::on_track(a, rc.right, x, y) && view_max(a, rc.right, rc.bottom) > 0;
            let now = if !free || x < p(SIDE) || on_track { None } else {
                row_at_scrolled(a, rc.right, x, y).filter(|&i| match plain(&a.pages[a.page].rows[i]) {
                    Row::Hero(kind @ (Hero::Device | Hero::Home), ..) => row_rect(a, rc.right, i, p(a.scroll)).is_some_and(|r| at(draw::hero_link(r, a.dpi)) || *kind == Hero::Home && at(draw::hero_network(r, a.dpi))),
                    row => keys::acts(row) || matches!(row, Row::State(..)),
                })
            };
            let crumb = if free { titlebar::link_at(x, y) } else { None };
            let mut changed = std::mem::replace(&mut a.hover, now) != now;
            if changed {
                a.keyed = None;
            }
            changed |= std::mem::replace(&mut a.crumb, crumb) != crumb;
            if let Some(Act::Found(i)) = hit { changed |= a.hit.replace(i) != Some(i); }
            let nav_changed = std::mem::replace(&mut a.nav_hover, nav) != nav;
            (changed, nav_changed, can_go_back(a) && at(back_rect(a.dpi)))
        });
        let back = fx::FX.with_borrow_mut(|f| std::mem::replace(&mut f.back_hover, on_back) != on_back);
        if changed || back {
            InvalidateRect(hwnd, null(), 0);
        } else if nav_changed {
            draw::invalidate_sidebar(hwnd, rc);
        }
        0
}

pub(super) unsafe fn on_lbuttondown(hwnd: HWND, lp: LPARAM) -> LRESULT {
        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rc);
        // an open list takes the click: an item is chosen, anywhere else only closes it
        let (x, y) = ((lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32);
            let search = GetDlgItem(hwnd, APP_SEARCH);
            if !search.is_null() {
                let r = search_rect(rc.right, APP.with_borrow(|a| a.dpi)).0;
                if PtInRect(&r, POINT { x, y }) != 0 {
                    APP.with_borrow_mut(|a| a.armed = None);
                    SetFocus(search);
                    return 0;
                }
            }
        if let Some(picked) = APP.with_borrow_mut(|a| {
            let it = pick_item(a, rc.right, rc.bottom, x, y);
            let pk = a.pick.take();
            if pk.is_some() { a.armed = None; } // a click in or around an open list disarms
            pk.map(|pk| it.map(|i| (pk.op, i)))
        }) {
            if let Some((op, i)) = picked {
                choose(hwnd, op, i);
            }
            InvalidateRect(hwnd, null(), 0);
            return 0;
        }
        let on_bar = APP.with_borrow(|a| (a.pending > 0 || a.prompt.is_some() || a.msg.is_some()) && PtInRect(&bar(rc.right, rc.bottom, a.dpi).0, POINT { x, y }) != 0);
        // a finished Wi-Fi message goes with the next click; a prompt, a running connection or a pairing keeps its own
        APP.with_borrow_mut(|a| {
            if a.prompt.is_none() && a.connecting.is_none() && !bt::pin_shown() && a.msg.take().is_some() {
                KillTimer(hwnd, MSG_TIMER);
            }
        });
        if on_bar {
            InvalidateRect(hwnd, null(), 0); // the row under the bar is not what was clicked
            return 0;
        }
        let act = click(x, y, rc.right, rc.bottom);
        if APP.with_borrow(searchbox::listing) && !matches!(&act, Some(Act::Search | Act::Found(_))) {
            searchbox::close(hwnd); // a click beside the open list only closes it
            return 0;
        }
        SetFocus(hwnd); // out of the search field
        // anything that is not a command row (a header, the sidebar, a blank margin) disarms a pending delete
        if !matches!(&act, Some(Act::Cmd(_))) {
            APP.with_borrow_mut(|a| a.armed = None);
        }
        match act {
            Some(Act::Do(Op::Radio)) => {
                wifi::set_radio(!RADIO.get().is_some_and(|r| r.0));
                SetTimer(hwnd, 2, 1500, None);
            }
            Some(Act::Do(op)) => display_or_mute(hwnd, op),
            Some(Act::Pick(op, row, at)) => open_pick(hwnd, op, row, at),
            Some(Act::Slide(dial, x, l, r)) => start_drag(hwnd, dial, l, r, x),
            Some(Act::Track(y)) => {
                if APP.with_borrow_mut(|a| chrome::press_track(a, rc.right, rc.bottom, y) && a.thumb.is_some()) {
                    SetCapture(hwnd);
                }
            }
            Some(Act::Nav(sidebar::Nav::User)) => open_page(hwnd, ACCOUNTS_PAGE),
            Some(Act::Nav(sidebar::Nav::Page(page))) => open_page(hwnd, page),
            Some(Act::Back) => go_back(hwnd),
            Some(Act::Up(k)) => titlebar::open_level(hwnd, k),
            Some(Act::Search) => { searchbox::focus(hwnd); return 0; }
            Some(Act::Found(i)) => searchbox::open(hwnd, i),
            Some(Act::Cmd(cmd)) => {
                let label = APP.with_borrow(|a| row_at_scrolled(a, rc.right, (lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32).and_then(|i| match plain(a.pages.get(a.page)?.rows.get(i)?) {
                    Row::Item(l, ..) => Some(l.clone()),
                    Row::Optional(_, l, _) => Some(l.clone()),
                    _ => None,
                }));
                run_cmd(hwnd, &label.unwrap_or_default(), cmd);
            }
            Some(Act::Gallery(x, l, r, slot)) => { look::pick_style(x, l, r, slot); InvalidateRect(hwnd, null(), 0); }
            Some(Act::Swatch(x)) => { look::pick_color(hwnd, x, col(rc.right, APP.with_borrow(|a| a.dpi)).0, col(rc.right, APP.with_borrow(|a| a.dpi)).1); InvalidateRect(hwnd, null(), 0); }
            Some(Act::BarPos(x)) => { let dpi = APP.with_borrow(|a| a.dpi); let (l, r) = col(rc.right, dpi); topbar_opts::position_ui::pick_position(x, l, r, dpi); InvalidateRect(hwnd, null(), 0); }
            Some(Act::PowerPill(x)) => { let dpi = APP.with_borrow(|a| a.dpi); let (l, r) = col(rc.right, dpi); topbar_opts::position_ui::click_power_order(x, l, r, dpi); InvalidateRect(hwnd, null(), 0); }
            Some(Act::BarMenuChip(ci, first, x)) => { let dpi = APP.with_borrow(|a| a.dpi); if topbar_opts::barmenu_ui::click_row(x, col(rc.right, dpi).1, dpi, ci, first) { refresh_page(hwnd); } }
            Some(Act::CtxMenuChip(idx, first, x)) => { let dpi = APP.with_borrow(|a| a.dpi); if menu::custom_ui::click_row(x, col(rc.right, dpi).1, dpi, idx, first) { refresh_page(hwnd); } }
            Some(Act::Arr(x, y)) => {
                let started = APP.with_borrow_mut(|a| {
                    let bx = arr_box(a, rc.right)?;
                    let (px, py) = arr_map(&a.layout, bx).desk(x, y);
                    let i = a.layout.iter().position(|m| px >= m.x && px < m.x + m.w && py >= m.y && py < m.y + m.h)?;
                    let m = a.layout[i];
                    a.arr = Some(ArrDrag { idx: i, grab: (px - m.x, py - m.y), cur: (m.x, m.y), moved: false });
                    Some(())
                });
                if started.is_some() {
                    SetCapture(hwnd);
                }
            }
            Some(Act::Flip(k, n, v)) => {
                if sys::set_hkcu_dword(k, n, v) {
                    if k == PERSONALIZE {
                        sys::announce_theme();
                    } else if k == ext::INET {
                        ext::proxy_changed();
                    }
                }
            }
            Some(Act::Menu(clsid, on)) => {
                menu::set(&clsid, on);
                refresh_page(hwnd);
            }
            Some(Act::MenuToggle(clsid)) => {
                menu::toggle_open(&clsid);
                refresh_page(hwnd);
                if menu::is_open(&clsid) {
                    let mut rc: RECT = std::mem::zeroed();
                    GetClientRect(hwnd, &mut rc);
                    APP.with_borrow_mut(|a| {
                        let ch = rc.bottom * 96 / a.dpi.max(1);
                        if let Some(pg) = a.pages.get(a.page) {
                            a.scroll = reveal_open_menu(&pg.rows, a.scroll, ch);
                        }
                    });
                    InvalidateRect(hwnd, null(), 0);
                }
            }
            Some(Act::Wifi(n)) => wifi_click(hwnd, n),
            Some(Act::Adapter(name)) => {
                EXPANDED.with_borrow_mut(|e| *e = if e.as_deref() == Some(name.as_str()) { None } else { Some(name) });
                refresh_page(hwnd);
            }
            None => {}
        }
        InvalidateRect(hwnd, null(), 0);
        0
}

pub(super) unsafe fn on_keydown(hwnd: HWND, wp: WPARAM) -> LRESULT {
        match wp as u16 {
            k if APP.with_borrow(|a| a.pick.is_some()) && pick_keys::press(hwnd, k) => {}
            VK_K | VK_E if GetKeyState(VK_CONTROL as i32) < 0 => searchbox::focus(hwnd),
            VK_F if APP.with_borrow(|a| a.page != APPS_PAGE) && GetKeyState(VK_CONTROL as i32) < 0 => searchbox::focus(hwnd),
            VK_F if GetKeyState(VK_CONTROL as i32) < 0 && APP.with_borrow(|a| a.page == APPS_PAGE) => {
                let search = GetDlgItem(hwnd, APP_SEARCH);
                SetFocus(search);
                SendMessageW(search, EM_SETSEL, 0, -1);
            }
            VK_ESCAPE if APP.with_borrow(|a| a.page == APPS_PAGE && !a.app_query.is_empty()) => {
                let search = GetDlgItem(hwnd, APP_SEARCH);
                SetWindowTextW(search, wide("").as_ptr());
                SetFocus(search);
            }
            VK_BACK if APP.with_borrow(|a| a.prompt.is_none()) => go_back(hwnd),
            VK_ESCAPE => {
                if APP.with_borrow(|a| a.pending > 0) { finish_confirm(hwnd, false); }
                else if APP.with_borrow(|a| a.prompt.is_some()) { close_prompt(hwnd); InvalidateRect(hwnd, null(), 0); }
                else if APP.with_borrow(can_go_back) { go_back(hwnd); }
            }
            VK_RETURN if APP.with_borrow(|a| a.pending > 0) => finish_confirm(hwnd, true),
            k @ (VK_TAB | VK_RETURN | VK_SPACE | VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) => _ = keys::press(hwnd, k),
            // a page without a working wheel: Page Up / Page Down scroll it, Home / End go to its ends
            k @ (VK_PRIOR | VK_NEXT | VK_HOME | VK_END) if APP.with_borrow(|a| a.pick.is_none() && a.prompt.is_none()) => {
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);
                let page = if matches!(k, VK_HOME | VK_END) { 1 << 24 } else { chrome::page_height(rc.bottom, APP.with_borrow(|a| a.dpi)) };
                clamp_scroll(hwnd, if matches!(k, VK_PRIOR | VK_HOME) { -page } else { page });
                InvalidateRect(hwnd, null(), 0);
            }
            _ => {}
        }
        0
}

