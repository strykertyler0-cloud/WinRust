//! The tree of the pages, as in the Settings of Windows 11: a few categories in the sidebar, and their pages under them.
//! Also which page a name or an `ms-settings:` address means.

use crate::state::*;

/// Above everything: a page with this parent is in the sidebar.
pub(crate) const TOP: usize = usize::MAX;

pub(crate) struct Node {
    /// The page above this one, `TOP` for a line of the sidebar.
    pub(crate) up: usize,
    pub(crate) glyph: &'static str,
    /// Lower-case names of the page. The first is the one Windows uses in its addresses (and in its policy that hides pages).
    pub(crate) keys: &'static [&'static str],
}

const fn n(up: usize, glyph: &'static str, keys: &'static [&'static str]) -> Node { Node { up, glyph, keys } }

/// Every page, by its number.
pub(crate) const NODES: [Node; PAGES] = [
    n(SYSTEM_PAGE, "\u{E7F4}", &["display", "nightlight", "screenrotation"]),
    n(SYSTEM_PAGE, "\u{E767}", &["sound", "apps-volume", "volume"]),
    n(SYSTEM_PAGE, "\u{E7E8}", &["powersleep", "batterysaver", "power", "battery"]),
    n(NETWORK_PAGE, "\u{E968}", &["network-advancedsettings", "network-ethernet", "ethernet", "dns"]),
    n(DEVICES_PAGE, "\u{E702}", &["bluetooth"]),
    n(PROGRAMS_PAGE, "\u{E71D}", &["appsfeatures", "apps"]),
    n(PROGRAMS_PAGE, "\u{ECAA}", &["defaultapps", "default"]),
    n(TOP, "\u{E895}", &["windowsupdate", "update"]),
    n(PERSONAL_PAGE, "\u{E771}", &["themes", "theme", "style"]),
    n(PERSONAL_PAGE, "\u{E91B}", &["personalization-background", "wallpaper", "background"]),
    n(PERSONAL_PAGE, "\u{E90E}", &["taskbar", "topbar", "barsettings"]),
    n(PERSONAL_PAGE, "\u{E8FD}", &["contextmenu", "rightclick"]),
    n(PRIVACY_PAGE, "\u{E83D}", &["windowsdefender", "security", "defender"]),
    n(DEVICES_PAGE, "\u{E92E}", &["shortcut", "hotkey"]),
    n(SYSTEM_PAGE, "\u{E946}", &["about"]),
    n(TOP, "\u{E770}", &["system"]),
    n(TOP, "\u{E772}", &["connecteddevices", "devices"]),
    n(TOP, "\u{E774}", &["network", "network-status", "network-airplanemode", "airplane"]),
    n(TOP, "\u{E771}", &["personalization"]),
    n(TOP, "\u{E71D}", &["programs"]),
    n(TOP, "\u{E77B}", &["accounts", "yourinfo", "account"]),
    n(TOP, "\u{E775}", &["time"]),
    n(TOP, "\u{E7FC}", &["gaming"]),
    n(TOP, "\u{E776}", &["easeofaccess", "accessibility"]),
    n(TOP, "\u{E72E}", &["privacy"]),
    n(SYSTEM_PAGE, "\u{EDA2}", &["storagesense", "storage"]),
    n(SYSTEM_PAGE, "\u{EA8F}", &["notifications"]),
    n(SYSTEM_PAGE, "\u{E7C4}", &["multitasking", "snap"]),
    n(SYSTEM_PAGE, "\u{F0E3}", &["clipboard"]),
    n(DEVICES_PAGE, "\u{E962}", &["mousetouchpad", "mouse"]),
    n(DEVICES_PAGE, "\u{E765}", &["typing", "keyboard"]),
    n(DEVICES_PAGE, "\u{E768}", &["autoplay"]),
    n(NETWORK_PAGE, "\u{E701}", &["network-wifi", "network-wifisettings", "wifi", "wlan"]),
    n(NETWORK_PAGE, "\u{E705}", &["network-vpn", "vpn"]),
    n(NETWORK_PAGE, "\u{E774}", &["network-proxy", "proxy"]),
    n(NETWORK_PAGE, "\u{E88A}", &["network-mobilehotspot", "hotspot"]),
    n(PERSONAL_PAGE, "\u{E790}", &["colors", "personalization-colors", "color"]),
    n(PERSONAL_PAGE, "\u{E8FC}", &["personalization-start", "startmenu"]),
    n(PERSONAL_PAGE, "\u{EC50}", &["explorer", "folder"]),
    n(PERSONAL_PAGE, "\u{E8D2}", &["fonts", "font"]),
    n(PROGRAMS_PAGE, "\u{E7B5}", &["startupapps", "startup", "autostart"]),
    n(TIME_PAGE, "\u{E787}", &["dateandtime", "clock", "date"]),
    n(TIME_PAGE, "\u{F2B7}", &["regionlanguage", "language", "region"]),
    n(GAMING_PAGE, "\u{E7FC}", &["gaming-gamemode", "gamemode"]),
    n(GAMING_PAGE, "\u{E7C8}", &["gaming-gamedvr", "gaming-gamebar", "gamebar", "captures"]),
    n(ACCESS_PAGE, "\u{E790}", &["easeofaccess-visualeffects", "visualeffects", "animation"]),
    n(ACCESS_PAGE, "\u{E8B0}", &["easeofaccess-mousepointer", "mousepointer", "cursor"]),
    n(ACCESS_PAGE, "\u{E765}", &["easeofaccess-keyboard", "stickykeys"]),
    n(PRIVACY_PAGE, "\u{E72E}", &["privacy-general", "advertising"]),
    n(PRIVACY_PAGE, "\u{E71D}", &["privacy-", "permission", "webcam", "microphone", "location"]),
    n(PERSONAL_PAGE, "\u{E7F4}", &["lockscreen"]),
    n(TOP, "\u{E80F}", &["home"]),
];

/// The lines of the sidebar, in Windows' order.
pub(crate) const SIDEBAR: [usize; 12] = [HOME_PAGE, SYSTEM_PAGE, DEVICES_PAGE, NETWORK_PAGE, PERSONAL_PAGE, PROGRAMS_PAGE, ACCOUNTS_PAGE, TIME_PAGE, GAMING_PAGE, ACCESS_PAGE, PRIVACY_PAGE, WU_PAGE];

/// The line of the sidebar a page is under (itself for a category).
pub(crate) fn root(page: usize) -> usize {
    let mut at = page;
    while let Some(up) = parent(at) { at = up; }
    at
}

/// The page above `page`.
pub(crate) fn parent(page: usize) -> Option<usize> {
    NODES.get(page).map(|n| n.up).filter(|&u| u != TOP)
}

/// The page a name or an address means: the exact name first, then the longest name in it. None: no page is called so.
pub(crate) fn named(arg: &str) -> Option<usize> {
    let a = arg.trim().to_ascii_lowercase();
    let a = a.strip_prefix("ms-settings:").unwrap_or(&a);
    let a = a.split(['?', '&']).next().unwrap_or(a);
    if a.is_empty() { return None; }
    if let Some(i) = NODES.iter().position(|n| n.keys.contains(&a)) { return Some(i); }
    let mut best: Option<(usize, usize)> = None;
    for (i, node) in NODES.iter().enumerate() {
        for k in node.keys.iter().filter(|k| a.contains(**k)) {
            if best.is_none_or(|(len, _)| k.len() > len) { best = Some((k.len(), i)); }
        }
    }
    best.map(|b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_hangs_under_a_line_of_the_sidebar() {
        for i in 0..PAGES {
            assert!(SIDEBAR.contains(&root(i)), "page {i}");
            assert_eq!(SIDEBAR.contains(&i), NODES[i].up == TOP, "page {i}");
            assert!(!NODES[i].glyph.is_empty() && !NODES[i].keys.is_empty());
        }
    }

    #[test]
    fn no_two_pages_have_the_same_name() {
        let mut all: Vec<&str> = NODES.iter().flat_map(|n| n.keys).copied().collect();
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n);
    }

    #[test]
    fn every_address_sent_here_has_a_page_called_so() {
        for name in winrust_common::settings::OWN_PAGES {
            let extra = ["shortcuts", "keyboardshortcuts"]; // these two contain the name of their page
            assert!(extra.contains(&name) || NODES.iter().any(|n| n.keys.contains(&name)), "{name}");
            assert!(named(name).is_some(), "{name}");
        }
    }

    #[test]
    fn addresses_of_windows_find_their_page() {
        for (arg, page) in [
            ("ms-settings:display", 0), ("ms-settings:personalization-colors", COLORS_PAGE), ("ms-settings:personalization", PERSONAL_PAGE),
            ("ms-settings:network-wifi", WIFI_PAGE), ("ms-settings:network-status", NETWORK_PAGE), ("ms-settings:privacy-webcam", PERMISSIONS_PAGE),
            ("ms-settings:privacy", PRIVACY_PAGE), ("ms-settings:easeofaccess-keyboard", ACCESS_KEYS_PAGE), ("ms-settings:easeofaccess-magnifier", ACCESS_PAGE),
            ("ms-settings:keyboardshortcuts", SHORTCUTS_PAGE), ("ms-settings:shortcuts", SHORTCUTS_PAGE), ("MS-Settings:Taskbar?x=1", TOPBAR_PAGE),
            ("ms-settings:dateandtime", DATE_PAGE), ("ms-settings:storagesense", STORAGE_PAGE), ("ms-settings:yourinfo", ACCOUNTS_PAGE),
        ] {
            assert_eq!(named(arg), Some(page), "{arg}");
        }
        assert_eq!((named("ms-settings:"), named(" "), named("more")), (None, None, None));
    }
}
