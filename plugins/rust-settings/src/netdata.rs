//! What the Network page shows, read in a thread: adapters, the radio, the networks and VPNs take 30-70 ms together.

use crate::{MAIN, ext, net, wifi};
use std::{ffi::c_void, ptr::null, sync::{Mutex, atomic::{AtomicBool, AtomicU8, Ordering::Relaxed}}};
use windows_sys::Win32::{
    Foundation::HWND,
    NetworkManagement::IpHelper::{MIB_IPINTERFACE_ROW, MIB_NOTIFICATION_TYPE, NotifyIpInterfaceChange},
    UI::WindowsAndMessaging::PostMessageW,
};

pub(crate) const WM_NET: u32 = 0x8000 + 7; // WM_APP + 7: a new `Data` is here

#[derive(Clone)]
pub(crate) struct Data {
    pub adapters: Vec<net::Adapter>,
    pub radio: Option<(bool, bool)>,
    pub networks: Vec<wifi::Net>,
    pub vpns: Vec<ext::Vpn>,
}

static DATA: Mutex<Option<Data>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);
static AGAIN: AtomicBool = AtomicBool::new(false);
static WATCHED: AtomicBool = AtomicBool::new(false);
/// Looks still to take after a change: whether the new connection reaches the internet is known only seconds later.
static LOOKS: AtomicU8 = AtomicU8::new(0);

unsafe extern "system" fn on_change(_: *const c_void, _: *const MIB_IPINTERFACE_ROW, _: MIB_NOTIFICATION_TYPE) {
    LOOKS.store(4, Relaxed);
}

/// Lets Windows say when a connection comes or goes, so that Home does not have to read the network all the time.
pub(crate) fn watch() {
    let mut handle = std::ptr::null_mut();
    // 0: IPv4 and IPv6; kept for as long as the window lives
    WATCHED.store(unsafe { NotifyIpInterfaceChange(0, Some(on_change), null(), false, &mut handle) } == 0, Relaxed);
}

/// Asked at every tick of the page: whether the network may be different from the last read.
pub(crate) fn changed() -> bool {
    if !WATCHED.load(Relaxed) { return true; }
    let n = LOOKS.load(Relaxed);
    if n > 0 {
        let _ = LOOKS.compare_exchange(n, n - 1, Relaxed, Relaxed); // fails when a change came in just now: the count starts again
    }
    n > 0
}

/// The last read; None before the first one has finished.
pub(crate) fn get() -> Option<Data> {
    DATA.lock().ok()?.clone()
}

/// Reads again in a thread, then posts `WM_NET`. Asked while reading, it reads once more: the state may have just changed.
pub(crate) fn read() {
    if BUSY.swap(true, Relaxed) {
        AGAIN.store(true, Relaxed);
        return;
    }
    std::thread::spawn(|| {
        crate::com::hold_mta();
        loop {
            let data = Data { adapters: net::adapters(), radio: wifi::radio(), networks: wifi::list(), vpns: ext::vpns() };
            if let Ok(mut d) = DATA.lock() {
                *d = Some(data);
            }
            unsafe { PostMessageW(MAIN.load(Relaxed) as HWND, WM_NET, 0, 0) };
            if !AGAIN.swap(false, Relaxed) {
                break;
            }
        }
        BUSY.store(false, Relaxed);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_looked_at_for_a_few_ticks_and_then_it_is_quiet() {
        assert!(changed(), "nobody watches: read every time");
        WATCHED.store(true, Relaxed);
        assert!(!changed());
        unsafe { on_change(null(), null(), 0) };
        assert_eq!((0..8).filter(|_| changed()).count(), 4);
        WATCHED.store(false, Relaxed);
    }
}
