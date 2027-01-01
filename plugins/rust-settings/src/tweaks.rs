//! Switches, lists and sliders for parts of Windows itself: the mouse, the keyboard, snapping, accessibility, permissions.
//! Everything goes through documented calls (`SystemParametersInfo`, the user's own registry keys); a row names one by its number.

use crate::sys;
use windows_sys::Win32::{Foundation::*, UI::{Accessibility::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};
use winrust_common::{quiet, reg};

// switches
pub(crate) const SNAP: u8 = 0;
pub(crate) const PRECISION: u8 = 1;
pub(crate) const SCROLL_INACTIVE: u8 = 2;
pub(crate) const ANIMATION: u8 = 3;
pub(crate) const POINTER_SHADOW: u8 = 4;
pub(crate) const POINTER_SONAR: u8 = 5;
pub(crate) const POINTER_VANISH: u8 = 6;
pub(crate) const STICKY: u8 = 7;
pub(crate) const FILTER: u8 = 8;
pub(crate) const TOGGLE: u8 = 9;
pub(crate) const CUES: u8 = 10;
pub(crate) const QUIET: u8 = 11;
// lists: from here on
const LISTS: u8 = 100;
pub(crate) const BUTTON: u8 = 100;
pub(crate) const MESSAGE_TIME: u8 = 101;
pub(crate) const MODE: u8 = 102;
// sliders
pub(crate) const SPEED: u8 = 0;
pub(crate) const LINES: u8 = 1;
pub(crate) const DELAY: u8 = 2;
pub(crate) const RATE: u8 = 3;

pub(crate) fn listed(id: u8) -> bool { id >= LISTS }

const KEEP: u32 = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;

/// The value `action` gives; None when Windows refuses.
fn ask<T: Default>(action: u32, param: u32) -> Option<T> {
    let mut v = T::default();
    (unsafe { SystemParametersInfoW(action, param, (&raw mut v).cast(), 0) } != 0).then_some(v)
}

fn flag(action: u32) -> Option<bool> { ask::<i32>(action, 0).map(|v| v != 0) }

/// The calls that take their value in place of the pointer.
fn tell(action: u32, value: usize) -> bool {
    unsafe { SystemParametersInfoW(action, 0, value as *mut _, KEEP) != 0 }
}

/// The three accessibility keys: their structures differ, their size and flags stand first in each. `f` changes the flags.
fn keys(id: u8, f: impl Fn(u32) -> u32) -> Option<u32> {
    unsafe fn run<T>(get: u32, set: u32, f: impl Fn(u32) -> u32) -> Option<u32> {
        unsafe {
            let mut v: T = std::mem::zeroed();
            let head = (&raw mut v).cast::<u32>();
            let size = size_of::<T>() as u32;
            *head = size;
            if SystemParametersInfoW(get, size, head.cast(), 0) == 0 { return None; }
            let (old, new) = (*head.add(1), f(*head.add(1)));
            if new != old {
                *head.add(1) = new;
                if SystemParametersInfoW(set, size, head.cast(), KEEP) == 0 { return None; }
            }
            Some(new)
        }
    }
    unsafe {
        match id {
            STICKY => run::<STICKYKEYS>(SPI_GETSTICKYKEYS, SPI_SETSTICKYKEYS, f),
            FILTER => run::<FILTERKEYS>(SPI_GETFILTERKEYS, SPI_SETFILTERKEYS, f),
            _ => run::<TOGGLEKEYS>(SPI_GETTOGGLEKEYS, SPI_SETTOGGLEKEYS, f),
        }
    }
}

/// Whether switch `id` is on; None: this Windows does not say.
pub(crate) fn get(id: u8) -> Option<bool> {
    match id {
        SNAP => flag(SPI_GETWINARRANGING),
        PRECISION => ask::<[i32; 3]>(SPI_GETMOUSE, 0).map(|m| m[2] != 0),
        SCROLL_INACTIVE => ask::<u32>(SPI_GETMOUSEWHEELROUTING, 0).map(|v| v == 2),
        ANIMATION => flag(SPI_GETCLIENTAREAANIMATION),
        POINTER_SHADOW => flag(SPI_GETCURSORSHADOW),
        POINTER_SONAR => flag(SPI_GETMOUSESONAR),
        POINTER_VANISH => flag(SPI_GETMOUSEVANISH),
        STICKY | FILTER | TOGGLE => keys(id, |f| f).map(|f| f & 1 != 0),
        CUES => flag(SPI_GETKEYBOARDCUES),
        QUIET => Some(quiet::on()),
        _ => None,
    }
}

/// The same as the plain function a row keeps.
pub(crate) fn on<const ID: u8>() -> Option<bool> { get(ID) }

pub(crate) fn set(id: u8, on: bool) -> bool {
    let v = usize::from(on);
    match id {
        SNAP => unsafe { SystemParametersInfoW(SPI_SETWINARRANGING, v as u32, std::ptr::null_mut(), KEEP) != 0 },
        PRECISION => {
            let mut m: [i32; 3] = if on { [6, 10, 1] } else { [0; 3] }; // the thresholds Windows' own switch writes
            unsafe { SystemParametersInfoW(SPI_SETMOUSE, 0, m.as_mut_ptr().cast(), KEEP) != 0 }
        }
        SCROLL_INACTIVE => tell(SPI_SETMOUSEWHEELROUTING, if on { 2 } else { 0 }),
        ANIMATION => {
            // minimising and maximising windows has a switch of its own; Windows' page turns both
            let mut a = ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: i32::from(on) };
            unsafe { SystemParametersInfoW(SPI_SETANIMATION, a.cbSize, (&raw mut a).cast(), KEEP) };
            tell(SPI_SETCLIENTAREAANIMATION, v)
        }
        POINTER_SHADOW => tell(SPI_SETCURSORSHADOW, v),
        POINTER_SONAR => tell(SPI_SETMOUSESONAR, v),
        POINTER_VANISH => tell(SPI_SETMOUSEVANISH, v),
        STICKY | FILTER | TOGGLE => keys(id, |f| if on { f | 1 } else { f & !1 }).is_some(),
        CUES => tell(SPI_SETKEYBOARDCUES, v),
        QUIET => { quiet::set(on); true }
        _ => false,
    }
}

pub(crate) fn flip(id: u8) -> bool { get(id).is_some_and(|on| set(id, !on)) }

/// How long a message stays, in seconds, as Windows offers it.
const TIMES: [u32; 6] = [5, 7, 15, 30, 60, 300];

/// The list `id` and its current entry.
pub(crate) fn choices(id: u8) -> (Vec<String>, Option<usize>) {
    let texts = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
    match id {
        BUTTON => (texts(&[tr!("rust_settings.left"), tr!("rust_settings.right")]), Some(usize::from(unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0))),
        MESSAGE_TIME => (TIMES.iter().map(|&s| if s < 60 { trf!("rust_settings.n_seconds", s) } else { trf!("rust_settings.n_minutes", s / 60) }).collect(),
            ask::<u32>(SPI_GETMESSAGEDURATION, 0).and_then(|v| TIMES.iter().position(|&t| t == v))),
        MODE => {
            let light = |name| sys::dword(crate::HKEY_CURRENT_USER, crate::PERSONALIZE, name).unwrap_or(1) != 0;
            let now = (light("AppsUseLightTheme"), light("SystemUsesLightTheme"));
            (texts(&[tr!("rust_settings.light"), tr!("rust_settings.dark")]), if now.0 != now.1 { None } else { Some(usize::from(!now.0)) })
        }
        _ => (vec![], None),
    }
}

/// The current entry of list `id`, or that it is none of them.
pub(crate) fn text<const ID: u8>() -> String {
    let (items, now) = choices(ID);
    now.and_then(|i| items.get(i).cloned()).unwrap_or_else(|| tr!("rust_settings.custom").into())
}

pub(crate) fn choose(id: u8, i: usize) -> bool {
    match id {
        BUTTON => {
            unsafe { SwapMouseButton(i32::from(i == 1)) };
            reg::set_text(r"HKCU\Control Panel\Mouse", "SwapMouseButtons", if i == 1 { "1" } else { "0" })
        }
        MESSAGE_TIME => TIMES.get(i).is_some_and(|&t| tell(SPI_SETMESSAGEDURATION, t as usize)),
        MODE => {
            let light = u32::from(i == 0);
            let done = ["AppsUseLightTheme", "SystemUsesLightTheme"].iter().all(|n| sys::set_hkcu_dword(crate::PERSONALIZE, n, light));
            sys::announce_theme();
            done
        }
        _ => false,
    }
}

/// The ends of slider `id`.
fn range(id: u8) -> (u32, u32) {
    match id {
        SPEED => (1, 20),
        LINES => (1, 20),
        DELAY => (0, 3),
        _ => (0, 31),
    }
}

/// Where slider `id` stands, 0 to 1. The delay runs from long to short, as on Windows' page.
pub(crate) fn level(id: u8) -> Option<f32> {
    let v = match id {
        SPEED => ask::<u32>(SPI_GETMOUSESPEED, 0)?,
        LINES => ask::<u32>(SPI_GETWHEELSCROLLLINES, 0)?,
        DELAY => 3 - ask::<u32>(SPI_GETKEYBOARDDELAY, 0)?.min(3),
        RATE => ask::<u32>(SPI_GETKEYBOARDSPEED, 0)?,
        _ => return None,
    };
    let (lo, hi) = range(id);
    Some((v.clamp(lo, hi) - lo) as f32 / (hi - lo) as f32)
}

/// The number a slider stands at.
pub(crate) fn number(id: u8, level: f32) -> u32 {
    let (lo, hi) = range(id);
    lo + (level.clamp(0.0, 1.0) * (hi - lo) as f32).round() as u32
}

pub(crate) fn set_level(id: u8, level: f32) {
    if self::level(id).is_some_and(|old| number(id, old) == number(id, level)) { return; } // a drag asks for every pixel
    let v = number(id, level);
    match id {
        SPEED => { tell(SPI_SETMOUSESPEED, v as usize); }
        LINES => unsafe { SystemParametersInfoW(SPI_SETWHEELSCROLLLINES, v, std::ptr::null_mut(), KEEP); },
        DELAY => unsafe { SystemParametersInfoW(SPI_SETKEYBOARDDELAY, 3 - v.min(3), std::ptr::null_mut(), KEEP); },
        RATE => unsafe { SystemParametersInfoW(SPI_SETKEYBOARDSPEED, v, std::ptr::null_mut(), KEEP); },
        _ => {}
    }
}

// ---- what apps may use ----

const CONSENT: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
/// The name of each permission in the registry.
const CAPS: [&str; 14] = ["location", "webcam", "microphone", "userNotificationListener", "contacts", "appointments", "email", "documentsLibrary",
    "picturesLibrary", "videosLibrary", "musicLibrary", "downloadsFolder", "graphicsCaptureProgrammatic", "appDiagnostics"];

pub(crate) fn allowed(id: u8) -> Option<bool> {
    let text = reg::get_text(&format!(r"{CONSENT}\{}", CAPS.get(id as usize)?), "Value")?;
    Some(text.eq_ignore_ascii_case("Allow"))
}

pub(crate) fn may<const ID: u8>() -> Option<bool> { allowed(ID) }

pub(crate) fn flip_allowed(id: u8) -> bool {
    let (Some(name), Some(on)) = (CAPS.get(id as usize), allowed(id)) else { return false };
    reg::set_text(&format!(r"{CONSENT}\{name}"), "Value", if on { "Deny" } else { "Allow" })
}

/// Empties the clipboard, and its history when Windows keeps one.
pub(crate) fn clear_clipboard(hwnd: HWND) -> bool {
    use windows_sys::Win32::System::DataExchange::*;
    let done = unsafe {
        OpenClipboard(hwnd) != 0 && {
            let ok = EmptyClipboard() != 0;
            CloseClipboard();
            ok
        }
    };
    if sys::dword(crate::HKEY_CURRENT_USER, r"Software\Microsoft\Clipboard", "EnableClipboardHistory") == Some(1) {
        let _ = windows::ApplicationModel::DataTransfer::Clipboard::ClearHistory();
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slider_reaches_both_ends_and_every_step() {
        for id in [SPEED, LINES, DELAY, RATE] {
            let (lo, hi) = range(id);
            assert_eq!((number(id, 0.0), number(id, 1.0), number(id, 7.0)), (lo, hi, hi));
            for v in lo..=hi {
                assert_eq!(number(id, (v - lo) as f32 / (hi - lo) as f32), v);
            }
        }
    }

    #[test]
    fn this_windows_answers_every_switch_and_slider() {
        for id in SNAP..=CUES { assert!(get(id).is_some(), "switch {id}"); }
        for id in SPEED..=RATE { assert!(level(id).is_some(), "slider {id}"); }
        assert!(get(CUES + 40).is_none() && level(9).is_none() && allowed(200).is_none());
    }

    #[test]
    fn lists_have_entries_and_switches_do_not() {
        for id in [BUTTON, MESSAGE_TIME, MODE] { assert!(listed(id) && choices(id).0.len() > 1); }
        assert!(!listed(QUIET) && choices(QUIET).0.is_empty());
    }
}
