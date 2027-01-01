//! What this PC really has: a page or a row about a part of Windows that is switched off, removed or not built in stays away.
//! Read once, when the window starts to need it; the network adapters are asked again (`netdata`), they come and go.

use crate::{netdata, state::*, sys, tree};
use std::sync::OnceLock;
use windows_sys::{Win32::{Devices::DeviceAndDriverInstallation::*, System::Registry::*}, core::GUID};
use winrust_common::svc;

pub(crate) struct Have {
    /// The Windows Update service can start.
    pub(crate) update: bool,
    /// Microsoft Defender is running (another antivirus or a tweak switches it off).
    pub(crate) defender: bool,
    pub(crate) firewall: bool,
    /// The app and the service of Windows Security.
    pub(crate) security_center: bool,
    pub(crate) bluetooth: bool,
    pub(crate) printers: bool,
    pub(crate) location: bool,
    /// The service of the mobile hotspot.
    pub(crate) hotspot: bool,
    pub(crate) notifications: bool,
    pub(crate) camera: bool,
    pub(crate) microphone: bool,
    pub(crate) game_bar: bool,
    pub(crate) battery: bool,
    /// Windows' own Settings, for what this window only links to.
    pub(crate) native: bool,
    hidden: Hidden,
}

/// Windows' policy that hides pages of Settings.
#[derive(Default, PartialEq, Debug)]
enum Hidden {
    #[default]
    Nothing,
    These(Vec<String>),
    AllBut(Vec<String>),
}

impl Hidden {
    /// `hide:about;windowsupdate` or `showonly:display`.
    fn parse(text: &str) -> Hidden {
        let text = text.trim().to_ascii_lowercase();
        let names = |list: &str| list.split(';').map(|s| s.trim().trim_start_matches("ms-settings:").to_string()).filter(|s| !s.is_empty()).collect();
        if let Some(list) = text.strip_prefix("hide:") {
            Hidden::These(names(list))
        } else if let Some(list) = text.strip_prefix("showonly:") {
            Hidden::AllBut(names(list))
        } else {
            Hidden::Nothing
        }
    }

    fn hides(&self, name: &str) -> bool {
        match self {
            Hidden::Nothing => false,
            Hidden::These(list) => list.iter().any(|h| h == name),
            Hidden::AllBut(list) => !list.iter().any(|h| h == name),
        }
    }
}

/// Whether a device of this kind is plugged in or built in now.
fn device(class: u128) -> bool {
    let (guid, mut n) = (GUID::from_u128(class), 0u32);
    // the list ends with an empty string: one character means no device
    unsafe { CM_Get_Device_Interface_List_SizeW(&mut n, &guid, std::ptr::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT) == CR_SUCCESS && n > 1 }
}

const BLUETOOTH_RADIO: u128 = 0x92383b0e_f90e_4ac9_8d44_8c2d0d0ebda2;
const CAMERA: u128 = 0xe5323777_f976_4f5b_9b55_b94699c46e44;
const POLICY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer";
const PACKAGES: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

fn read() -> Have {
    let can_start = |name: &str| svc::start_mode(name).is_some_and(|m| m != "disabled");
    let policy = [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER].into_iter().find_map(|root| sys::string_long(root, POLICY, "SettingsPageVisibility"));
    let packages = sys::subkeys(HKEY_CURRENT_USER, PACKAGES);
    // the list keeps the names of removed packages: only one whose folder is there is installed
    let package = |name: &str| packages.iter().filter(|p| p.starts_with(name)).any(|p| {
        sys::string_long(HKEY_CURRENT_USER, &format!(r"{PACKAGES}\{p}"), "PackageRootFolder").is_some_and(|f| std::path::Path::new(&f).exists())
    });
    Have {
        update: can_start("wuauserv"),
        defender: svc::running("WinDefend"),
        firewall: can_start("mpssvc"),
        security_center: can_start("wscsvc") && package("Microsoft.SecHealthUI_"),
        bluetooth: can_start("bthserv") && device(BLUETOOTH_RADIO),
        printers: can_start("Spooler"),
        location: can_start("lfsvc"),
        hotspot: can_start("icssvc"),
        notifications: can_start("WpnService"),
        camera: device(CAMERA),
        microphone: !crate::audio::devices(true).is_empty(),
        game_bar: package("Microsoft.XboxGamingOverlay_"),
        battery: crate::power::percent().is_some(),
        native: std::path::Path::new(&format!(r"{}\ImmersiveControlPanel\SystemSettings.exe", winrust_common::launch::windows_dir())).is_file(),
        hidden: policy.as_deref().map(Hidden::parse).unwrap_or_default(),
    }
}

pub(crate) fn have() -> &'static Have {
    static HAVE: OnceLock<Have> = OnceLock::new();
    HAVE.get_or_init(read)
}

/// A Wi-Fi adapter is there.
pub(crate) fn wifi() -> bool {
    static FIRST: OnceLock<bool> = OnceLock::new();
    match netdata::get() {
        Some(d) => d.radio.is_some(),
        None => *FIRST.get_or_init(|| crate::net::adapters().iter().any(|a| a.wifi)),
    }
}

/// Something that sends: only then airplane mode means anything.
pub(crate) fn wireless() -> bool { wifi() || have().bluetooth }

/// Windows' own page `uri` can be opened from here.
pub(crate) fn native(uri: &str) -> bool {
    have().native && !have().hidden.hides(uri.trim_start_matches("ms-settings:"))
}

/// Whether this PC has what the page is about.
pub(crate) fn page(page: usize, topbar: bool) -> bool {
    let h = have();
    let there = match page {
        WU_PAGE => h.update,
        BT_PAGE => h.bluetooth,
        WIFI_PAGE => wifi(),
        HOTSPOT_PAGE => wifi() && h.hotspot,
        NOTIFY_PAGE => h.notifications,
        CAPTURES_PAGE => h.game_bar,
        TOPBAR_PAGE | START_PAGE => topbar,
        _ => true,
    };
    there && !h.hidden.hides_page(page)
}

impl Hidden {
    /// Categories are not hidden by themselves: Windows has no address for most of them.
    fn hides_page(&self, page: usize) -> bool {
        let node = &tree::NODES[page];
        match self {
            Hidden::Nothing => false,
            Hidden::These(_) => self.hides(node.keys[0]),
            Hidden::AllBut(_) => if node.up == tree::TOP && page != WU_PAGE {
                (0..PAGES).all(|i| tree::parent(i) != Some(page) || self.hides_page(i))
            } else {
                node.keys.iter().all(|k| self.hides(k))
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_policy_hides_the_pages_it_names() {
        let h = Hidden::parse(" hide:windowsupdate;About; ");
        assert_eq!(h, Hidden::These(vec!["windowsupdate".into(), "about".into()]));
        assert!(h.hides_page(WU_PAGE) && h.hides_page(ABOUT_PAGE) && !h.hides_page(0) && !h.hides_page(SYSTEM_PAGE));
    }

    #[test]
    fn show_only_leaves_the_named_pages_and_what_they_are_under() {
        let h = Hidden::parse("showonly:display");
        assert!(!h.hides_page(0) && !h.hides_page(SYSTEM_PAGE));
        assert!(h.hides_page(1) && h.hides_page(GAMING_PAGE) && h.hides_page(WU_PAGE));
    }

    #[test]
    fn no_policy_hides_nothing() {
        for text in ["", "display", "hide"] {
            assert_eq!(Hidden::parse(text), Hidden::Nothing);
        }
        assert!((0..PAGES).all(|i| !Hidden::Nothing.hides_page(i)));
    }
}
