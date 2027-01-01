//! What stands above the cards of some pages: the PC with the picture of its desktop, the connection, the account, the clock.

use super::cache::picture;
use super::*;

const PIC_W: i32 = 120;
const PIC_H: i32 = 68;

/// The size of the picture at the left (logical px).
fn picture_size(kind: Hero) -> (i32, i32) {
    match kind {
        Hero::Device | Hero::Home => (PIC_W, PIC_H),
        Hero::Net => (56, 56),
        Hero::Account => (72, 72),
        Hero::Clock => (0, 0),
    }
}

/// The text a click on the header follows, below the name of the PC.
pub(crate) fn link(r: RECT, dpi: i32) -> RECT {
    let p = |v: i32| v * dpi / 96;
    let left = r.left + p(PIC_W + 16);
    RECT { left, top: r.top + p(50), right: left + p(160), bottom: r.top + p(72) }
}

/// The state of the network at the right end of Home; empty where the name of the PC needs the room.
pub(crate) fn network(r: RECT, dpi: i32) -> RECT {
    let p = |v: i32| v * dpi / 96;
    if r.right - r.left < p(600) { return RECT { left: r.right, bottom: r.top, ..r }; }
    RECT { left: (r.right - p(230)).max(r.left + (r.right - r.left) / 2), top: r.top + p(6), right: r.right, bottom: r.top + p(66) }
}

/// Time (without seconds) and long date, in the user's format.
fn now() -> (String, String) {
    use windows_sys::Win32::Globalization::{DATE_LONGDATE, GetDateFormatEx, GetTimeFormatEx, TIME_NOSECONDS};
    let (mut time, mut date) = ([0u16; 80], [0u16; 120]);
    let (n, m) = unsafe {
        (
            GetTimeFormatEx(null(), TIME_NOSECONDS, null(), null(), time.as_mut_ptr(), time.len() as i32),
            GetDateFormatEx(null(), DATE_LONGDATE, null(), null(), date.as_mut_ptr(), date.len() as i32, null()),
        )
    };
    let text = |b: &[u16], n: i32| String::from_utf16_lossy(&b[..(n - 1).max(0) as usize]);
    (text(&time, n), text(&date, m))
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn paint(mem: HDC, ink: &mut Ink, a: &App, t: &Theme, r: RECT, kind: Hero, title: &str, sub: &str, hover: bool) {
    let p = |v: i32| v * a.dpi / 96;
    let rd = |v: i32| if t.square { 0 } else { p(v) };
    let (w, h) = picture_size(kind);
    let pic = RECT { left: r.left, top: r.top + p(1), right: r.left + p(w), bottom: r.top + p(1 + h) };
    let mut left = pic.right + p(16);
    let line = |top: i32, high: i32| RECT { left, right: r.right, top: r.top + p(top), bottom: r.top + p(top + high) };
    unsafe {
        match kind {
            Hero::Device | Hero::Home => {
                let playing = winrust_common::live_wallpaper::Live::load();
                let (path, mtime) = backdrop::shown(&playing);
                picture(mem, pic, rd(12), (path.as_deref(), mtime));
                let mut parts = sub.split('\n');
                let model = parts.next().unwrap_or_default();
                let end = if kind == Hero::Home { network(r, a.dpi).left } else { r.right };
                let cut = |r: RECT| RECT { right: end, ..r };
                ink.bold(20.0, title, cut(line(4, 28)), t.fg, DT_LEFT);
                ink.body(BODY, model, cut(line(30, 20)), t.fg, DT_LEFT);
                ink.body(BODY, tr!("rust_settings.rename"), link(r, a.dpi), mix(t.accent, t.fg, if hover { 0.1 } else { 0.35 }), DT_LEFT);
                if let (Hero::Home, Some(name)) = (kind, parts.next())
                    && end < r.right {
                    let state = parts.next().unwrap_or_default();
                    let on = parts.next() == Some("1");
                    let area = network(r, a.dpi);
                    let tw = text_width(mem, a.fonts[4], name).max(text_width(mem, a.fonts[3], state));
                    let x = (area.right - p(16) - tw).max(area.left + p(28));
                    ink.icon(20.0, if on { "\u{E774}" } else { "\u{F384}" }, RECT { left: x - p(38), right: x - p(14), ..area }, if on { t.fg } else { t.dim }, DT_CENTER);
                    ink.bold(BODY, name, RECT { left: x, top: area.top + p(10), bottom: area.top + p(32), ..area }, t.fg, DT_LEFT);
                    ink.body(SMALL, state, RECT { left: x, top: area.top + p(32), bottom: area.top + p(50), ..area }, t.dim, DT_LEFT);
                }
            }
            Hero::Net => {
                let on = !sub.is_empty();
                glass::with_canvas(mem, |g| glass::fill_rounded_on(g, pic, t.accent, 0.16, rd(56)));
                ink.icon(28.0, if on { "\u{E774}" } else { "\u{F384}" }, pic, t.accent, DT_CENTER);
                ink.bold(20.0, title, line(6, 28), t.fg, DT_LEFT);
                ink.body(BODY, sub, line(34, 20), t.dim, DT_LEFT);
            }
            Hero::Account => {
                avatar(mem, ink, a, t, pic);
                ink.bold(20.0, title, line(10, 28), t.fg, DT_LEFT);
                ink.body(BODY, tr!("rust_settings.local_account"), line(38, 20), t.dim, DT_LEFT);
                ink.body(BODY, sub, line(57, 20), t.dim, DT_LEFT);
            }
            Hero::Clock => {
                left = r.left;
                let line = |top: i32, high: i32| RECT { left, right: r.right, top: r.top + p(top), bottom: r.top + p(top + high) };
                let (time, date) = now();
                ink.bold(36.0, &time, line(0, 46), t.fg, DT_LEFT);
                ink.body(BODY, &date, line(46, 20), t.fg, DT_LEFT);
                ink.body(BODY, sub, line(66, 20), t.dim, DT_LEFT);
            }
        }
    }
}

/// The picture of the signed-in user, round; a figure on a plain disc without one.
pub(crate) unsafe fn avatar(mem: HDC, ink: &mut Ink, a: &App, t: &Theme, r: RECT) {
    let size = r.right - r.left;
    let round = if t.square { 0 } else { size };
    match account_picture() {
        Some(path) => unsafe { picture(mem, r, round, (Some(path), None)) },
        None => {
            unsafe { glass::with_canvas(mem, |g| glass::fill_rounded_on(g, r, t.fg, 0.14, round)) };
            ink.icon(size as f32 * 48.0 / a.dpi as f32 * 0.9, "\u{E77B}", r, t.fg, DT_CENTER);
        }
    }
}

/// The user's account picture, else the one Windows shows for everybody; looked up once.
fn account_picture() -> Option<&'static std::path::Path> {
    static FOUND: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    FOUND.get_or_init(|| {
        let own = winrust_common::account::sid().and_then(|sid| {
            let key = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\AccountPicture\Users\{sid}");
            ["Image192", "Image96", "Image208", "Image240", "Image64", "Image48"].iter().find_map(|n| sys::string(HKEY_LOCAL_MACHINE, &key, n)).map(std::path::PathBuf::from)
        });
        let shared = std::env::var_os("ProgramData").map(|d| std::path::PathBuf::from(d).join(r"Microsoft\User Account Pictures\user-192.png"));
        own.filter(|p| p.is_file()).or(shared.filter(|p| p.is_file()))
    }).as_deref()
}
