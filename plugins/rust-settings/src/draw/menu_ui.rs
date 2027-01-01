//! Drawing of the rows with something at their right end that is not a value: the chevron of a page, the button of an action,
//! the folder or trash button, and the right-click menu's handlers with their details.

use super::cache::program_icon;
use super::*;

/// What stands at the right end of a `Row::Item`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum End {
    /// Leads to another page.
    Chevron,
    /// Opens something outside this window.
    Outside,
    /// Does something at once: a button with this text.
    Button(&'static str),
    /// A button that shows the row's value (what a click changes).
    Value,
    /// A small button with this icon beside the value.
    Side(&'static str),
}

pub(crate) fn end(cmd: &Cmd) -> End {
    match cmd {
        Cmd::OpenPage(_) | Cmd::BarView(_) | Cmd::SecView(_) | Cmd::OpenShortcuts(_) | Cmd::MoreWalls | Cmd::BarAction(_) | Cmd::CtxMenuAction(_) | Cmd::SecToggle(_) => End::Chevron,
        Cmd::NativeSettings(_) | Cmd::ControlApplet(_) | Cmd::DefenderUri(_) | Cmd::ThemesPage | Cmd::WallpaperSite(_) | Cmd::Portal | Cmd::DefaultApps(..) | Cmd::AdapterStatus(..) | Cmd::Engine => End::Outside,
        Cmd::BtDevice(_) | Cmd::BtRemove(_) => End::Side("\u{E74D}"),
        Cmd::Reveal(_) => End::Side("\u{E8B7}"),
        Cmd::AppsSort | Cmd::UiFont => End::Value,
        Cmd::Vpn(v) => End::Button(if v.on { tr!("rust_settings.verb_disconnect") } else { tr!("rust_settings.verb_connect") }),
        Cmd::DisconnectWifi(_) => End::Button(tr!("rust_settings.verb_disconnect")),
        Cmd::BtPair(_) => End::Button(tr!("rust_settings.verb_connect")),
        Cmd::BtScan => End::Button(if bt::picker_open() { tr!("rust_settings.verb_refresh") } else { tr!("rust_settings.verb_add") }),
        Cmd::BtStop => End::Button(tr!("rust_settings.verb_stop")),
        Cmd::HiddenWifi | Cmd::AddExclusion | Cmd::AddVideo => End::Button(tr!("rust_settings.verb_add")),
        Cmd::CleanTemp => End::Button(tr!("rust_settings.verb_clean")),
        Cmd::EmptyBin => End::Button(tr!("rust_settings.verb_empty")),
        Cmd::ClearClipboard => End::Button(tr!("rust_settings.verb_clear")),
        Cmd::Uninstall(..) => End::Button(tr!("rust_settings.verb_uninstall")),
        Cmd::Check => End::Button(tr!("rust_settings.verb_check")),
        Cmd::Install(_) | Cmd::PickUpdate(_) | Cmd::PickAllUpdates => End::Button(tr!("rust_settings.verb_install")),
        Cmd::Wallpaper | Cmd::LockWallpaper | Cmd::ScanFolder => End::Button(tr!("rust_settings.verb_browse")),
        Cmd::LockFromDesktop | Cmd::Video(_) => End::Button(tr!("rust_settings.verb_use")),
        Cmd::LiveOff => End::Button(tr!("rust_settings.verb_stop")),
        Cmd::ResetColors | Cmd::ResetUiFont => End::Button(tr!("rust_settings.verb_reset")),
        Cmd::Defender(_) => End::Button(tr!("rust_settings.verb_start")),
        Cmd::Restore(_) => End::Button(tr!("rust_settings.verb_restore")),
        Cmd::RemoveExclusion(_) | Cmd::RemoveVideo(_) => End::Button(tr!("rust_settings.verb_remove")),
        Cmd::CopyWindowsInfo(_) | Cmd::CopyHardwareInfo(_) => End::Button(tr!("rust_settings.verb_copy")),
        Cmd::BtFiles(_) | Cmd::Startup(..) | Cmd::StartupTask(_) => End::Button(tr!("rust_settings.verb_open")),
    }
}

/// Where the chevron of a row is.
pub(super) fn end_box(r: RECT, p: &dyn Fn(i32) -> i32) -> RECT {
    RECT { left: r.right - p(40), right: r.right - p(8), ..r }
}

/// The label, subtitle and expand arrow of a right-click menu handler; its switch is drawn by the caller.
pub(crate) fn menu_row(ink: &mut Ink, e: &menu::Entry, r: RECT, inner: RECT, t: &Theme, p: &dyn Fn(i32) -> i32) {
    let open = menu::is_open(&e.clsid);
    row_label(ink, &e.name, Some(&e.subtitle), r, RECT { right: inner.right - p(40), ..inner }, t.fg, t.dim, p);
    let arrow = RECT { left: inner.right - p(32), right: inner.right, ..inner };
    ink.icon(12.0, if open { "\u{E70E}" } else { "\u{E70D}" }, arrow, t.fg, DT_CENTER);
}

/// One indented, compact detail line under an expanded handler: a muted label on the left, its value on the right;
/// the file line gets the folder button that shows the module in Explorer.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn paint_detail(ink: &mut Ink, mem: HDC, a: &App, t: &Theme, d: &menu::Detail, r: RECT, inner: RECT, p: &dyn Fn(i32) -> i32) {
    let inner = RECT { left: inner.left + p(DETAIL_INDENT), ..inner };
    let (label, value, right) = match d {
        menu::Detail::Info(label, value) => (label, value, inner.right),
        menu::Detail::File { label, path } => {
            unsafe { side_button(ink, mem, r, inner.right, t, a.dpi, "\u{E8B7}", t.fg) };
            (label, path, inner.right - p(SIDE_BTN) - p(10))
        }
    };
    let lw = unsafe { text_width(mem, a.fonts[0], label) }.min(((right - inner.left) / 2).max(0));
    ink.body(13.0, label, RECT { right: inner.left + lw, ..inner }, t.dim, DT_LEFT);
    ink.body(13.0, value, RECT { left: inner.left + lw + p(12), right, ..inner }, t.fg, DT_RIGHT);
}

/// The button at the right end of a row: a folder (shows the file in Explorer) or a trash can.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn side_button(ink: &mut Ink, mem: HDC, r: RECT, right: i32, t: &Theme, dpi: i32, glyph: &str, color: u32) {
    let p = |v: i32| (v as f64 * (dpi as f64 / 96.0)) as i32;
    let bh = p(28);
    let top = (r.top + r.bottom - bh) / 2;
    let br = RECT { left: right - p(SIDE_BTN), top, right, bottom: top + bh };
    unsafe { glass::with_canvas(mem, |g| glass::field(g, br, t, if t.square { 0 } else { p(8) }, 0.0)); }
    ink.icon(14.0, glyph, br, color, DT_CENTER);
}

/// A `Row::Item`: its label (with an optional hint) at the left, its value beside what stands at its right end. `k`: how lit it
/// is under the pointer.
#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn paint_item(mem: HDC, ink: &mut Ink, a: &App, t: &Theme, r: RECT, inner: RECT, hint: Option<&str>, label: &str, value: &str, cmd: &Cmd, k: f32, p: &dyn Fn(i32) -> i32) {
    let mut inner = inner;
    if let Cmd::Uninstall(_, src) = cmd {
        // the program's icon on the left, as in Windows' list
        let sz = p(24);
        let ic = unsafe { program_icon(src, sz) };
        unsafe { DrawIconEx(mem, r.left + p(16), (r.top + r.bottom - sz) / 2, ic, sz, sz, 0, null_mut(), DI_NORMAL); }
        inner.left = r.left + p(TEXT_X);
    }
    let bt = if let Cmd::BtDevice(id) = cmd { Some(id.as_str()) } else { None };
    let armed = a.armed.as_deref() == Some(bt.unwrap_or(label)); // two devices can have one name
    let again = tr!("rust_settings.click_again");
    let mut right = inner.right;
    let mut shown = value;
    match end(cmd) {
        End::Chevron => {
            ink.icon(12.0, "\u{E76C}", end_box(r, p), t.fg, DT_CENTER);
            right = r.right - p(48);
        }
        End::Outside => {
            ink.icon(14.0, "\u{E8A7}", end_box(r, p), t.fg, DT_CENTER);
            right = r.right - p(48);
        }
        End::Side(glyph) => {
            unsafe { side_button(ink, mem, r, inner.right, t, a.dpi, glyph, if armed { t.bad } else { t.fg }) };
            right -= p(SIDE_BTN + 12);
            if armed { shown = again; }
        }
        kind => {
            let verb = match kind { _ if armed => again, End::Button(verb) => verb, _ => value };
            if kind == End::Value { shown = ""; }
            let w = (unsafe { text_width(mem, a.fonts[0], verb) } + p(24)).max(p(96)).min((inner.right - inner.left) / 2);
            let mid = (r.top + r.bottom) / 2;
            let b = RECT { left: inner.right - w, right: inner.right, top: mid - p(16), bottom: mid + p(16) };
            // what installs or connects is the page's main button, as in Windows
            let main = !t.themed && matches!(cmd, Cmd::Check | Cmd::Install(_) | Cmd::BtScan);
            unsafe {
                glass::with_canvas(mem, |g| {
                    let d = if t.square { 0 } else { p(8) };
                    if main { glass::fill_rounded_on(g, b, mix(t.accent, t.bg, 0.1 * k), 1.0, d) } else { glass::field(g, b, t, d, k) }
                });
            }
            ink.body(BODY, verb, b, if armed { t.bad } else if main { t.on_accent } else { t.fg }, DT_CENTER);
            right = b.left - p(16);
        }
    }
    let done = matches!(cmd, Cmd::DefaultApps(_, true));
    if done {
        ink.icon(14.0, "\u{E73E}", RECT { right, ..inner }, good(t), DT_RIGHT);
        right -= p(24);
    }
    let room = (right - inner.left).max(0);
    let vw = if shown.is_empty() { 0 } else { unsafe { text_width(mem, a.fonts[0], shown) }.min(room * 3 / 5) };
    let lr = RECT { right: if vw > 0 { right - vw - p(16) } else { right }, ..inner };
    row_label(ink, label, hint, r, lr, if armed { t.bad } else { t.fg }, t.dim, p);
    if vw > 0 {
        let lit = matches!(cmd, Cmd::DefaultApps(_, false)) || matches!(cmd, Cmd::Vpn(v) if v.on) || shown == tr!("rust_settings.connected");
        let color = if armed { t.bad } else if done { good(t) } else if lit { t.accent } else { t.dim };
        ink.body(BODY, shown, RECT { left: right - vw - p(2), right, ..inner }, color, DT_RIGHT);
    }
}
