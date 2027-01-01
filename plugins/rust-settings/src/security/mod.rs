//! The Security page: a list of its parts plus their rows, backed by Security Center,
//! Defender WMI (`root\Microsoft\Windows\Defender`), DeviceGuard WMI (`root\Microsoft\Windows\DeviceGuard`),
//! `INetFwPolicy2` COM, and the registry. Documented Win32/COM/WMI/registry calls only (no shell, no `reg.exe`, no PowerShell).
//! Settings locked by Windows Tamper Protection (or without a direct API) open the matching `windowsdefender://` page.
use super::*;
use std::{
    ffi::c_void,
    sync::{
        Mutex, OnceLock,
        atomic::AtomicBool,
    },
};

static BUSY: AtomicBool = AtomicBool::new(false);
/// The threat history; None until it is read (again).
static THREATS: Mutex<Option<Vec<Threat>>> = Mutex::new(None);
static READING: AtomicBool = AtomicBool::new(false);
/// Cached Defender status & preferences; None until read on a background thread.
static DEF: Mutex<Option<DefState>> = Mutex::new(None);
static DEF_READING: AtomicBool = AtomicBool::new(false);
/// Running Memory integrity (HVCI) state from `Win32_DeviceGuard` (fallback: initial registry state captured once).
static HVCI_RUNNING: OnceLock<Option<bool>> = OnceLock::new();
static HVCI_BOOT_FALLBACK: OnceLock<Option<bool>> = OnceLock::new();
thread_local! {
    static VIEW: std::cell::Cell<SecView> = const { std::cell::Cell::new(SecView::Home) };
}

const NO_WINDOW: u32 = 0x0800_0000;
const DEFENDER: &str = r"SOFTWARE\Microsoft\Windows Defender";
const FW_BASE: &str = r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy";
const EXPLORER_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer";
const SYSTEM_POL: &str = r"SOFTWARE\Policies\Microsoft\Windows\System";
const EDGE_SMARTSCREEN_KEY: &str = r"Software\Microsoft\Edge\SmartScreenEnabled";
const EDGE_PUA_KEY: &str = r"Software\Microsoft\Edge\SmartScreenPuaEnabled";
const EDGE_POL: &str = r"SOFTWARE\Policies\Microsoft\Edge";
const HVCI_KEY: &str = r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity";
const LSA_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Lsa";
const DEFENDER_NS: &str = r"root\Microsoft\Windows\Defender";
const DEVICE_GUARD_NS: &str = r"root\Microsoft\Windows\DeviceGuard";

#[derive(Debug, Clone, Default)]
struct DefState {
    available: bool,
    tamper: bool,
    realtime: Option<bool>,
    behavior: Option<bool>,
    ioav: Option<bool>,
    script: Option<bool>,
    maps: Option<u8>,    // 0 off, 1 basic, 2 advanced
    samples: Option<u8>, // 0 prompt, 1 safe, 2 never, 3 all
    pua: Option<u8>,     // 0 off, 1 on, 2 audit
    cfa: Option<u8>,     // 0 off, 1 on, 2 audit
    version: Option<String>,
    exclusions: Option<Vec<String>>,
}

#[derive(Debug, PartialEq)]
struct Threat {
    name: String,
    date: String,
    action: String,
    quarantined: bool,
    path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SecOp {
    Firewall { profile: u8, on: bool }, // 1 domain, 2 private, 4 public
    SmartScreen(bool),
    MemoryIntegrity(bool),
    MpBool { prop: &'static str, value: bool },
    MpU8 { prop: &'static str, value: u8 },
    AddExclusion(String),
    RemoveExclusion(String),
}

/// The next look at the page reads Defender state and threat history again.
pub(super) fn forget() {
    *THREATS.lock().unwrap() = None;
    *DEF.lock().unwrap() = None;
}


mod defender;
mod ops;
mod rows;
mod status;
mod views;
mod wmi;

pub(super) use views::{SecView, close_view, glyph, is_home, open_view, show, trail, view_titles};
pub(super) use defender::{add_exclusion, defender, open_uri, remove_exclusion, restore, toggle, toggle_defender};
pub(super) use ops::run_cli;
pub(super) use rows::rows;
pub(super) use status::{edge_smartscreen_on, pua_on};

#[cfg(test)]
mod tests {
    use super::*;
    use super::views::*;
    use super::defender::*;
    use super::ops::*;

    #[test]
    fn one_row_per_detection_with_its_latest_action() {
        let event = |id: &str, action: &str| format!("<Event xmlns='x'><EventData><Data Name='Detection ID'>{id}</Data><Data Name='Detection Time'>2026-12-10T13:31:22Z</Data><Data Name='Threat Name'>Trojan:A&amp;B</Data><Data Name='Path'>file:_C:\\x.dll</Data><Data Name='Action Name'>{action}</Data><Data Name='Action ID'>2</Data></EventData></Event>");
        let got = parse(&(event("1", "Quarantine") + &event("1", "Not Applicable") + &event("2", "Remove")));
        assert_eq!(got.len(), 2);
        assert_eq!(got[0], Threat { name: "Trojan:A&B".into(), date: "2026-12-10".into(), action: "Quarantine".into(), quarantined: true, path: r"C:\x.dll".into() });
        assert!(parse("").is_empty());
    }

    #[test]
    fn parse_op_accepts_only_allowlisted_ops_and_ranges() {
        let s = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(parse_op(&s(&["fw", "1", "1"])), Some(SecOp::Firewall { profile: 1, on: true }));
        assert_eq!(parse_op(&s(&["fw", "2", "0"])), Some(SecOp::Firewall { profile: 2, on: false }));
        assert_eq!(parse_op(&s(&["fw", "4", "1"])), Some(SecOp::Firewall { profile: 4, on: true }));
        assert_eq!(parse_op(&s(&["fw", "3", "1"])), None);
        assert_eq!(parse_op(&s(&["smartscreen", "0"])), Some(SecOp::SmartScreen(false)));
        assert_eq!(parse_op(&s(&["hvci", "1"])), Some(SecOp::MemoryIntegrity(true)));
        assert_eq!(parse_op(&s(&["mp-bool", "realtime", "1"])), Some(SecOp::MpBool { prop: "DisableRealtimeMonitoring", value: true }));
        assert_eq!(parse_op(&s(&["mp-bool", "unknown", "1"])), None);
        assert_eq!(parse_op(&s(&["mp-u8", "pua", "2"])), Some(SecOp::MpU8 { prop: "PUAProtection", value: 2 }));
        assert_eq!(parse_op(&s(&["mp-u8", "pua", "3"])), None);
        assert_eq!(parse_op(&s(&["mp-u8", "samples", "3"])), Some(SecOp::MpU8 { prop: "SubmitSamplesConsent", value: 3 }));
        assert_eq!(parse_op(&s(&["excl-add", r"C:\Dev Folder"])), Some(SecOp::AddExclusion(r"C:\Dev Folder".into())));
        assert_eq!(parse_op(&s(&["excl-add", ""])), None);
        assert_eq!(parse_op(&s(&["excl-rm", "bad\npath"])), None);
    }

    #[test]
    fn sec_op_round_trips_through_cli_args() {
        for op in [
            SecOp::Firewall { profile: 2, on: true },
            SecOp::SmartScreen(false),
            SecOp::MemoryIntegrity(true),
            SecOp::MpBool { prop: "DisableIOAVProtection", value: false },
            SecOp::MpU8 { prop: "EnableControlledFolderAccess", value: 1 },
            SecOp::AddExclusion(r"C:\My Projects\Build\".into()),
            SecOp::RemoveExclusion(r"C:\Temp".into()),
        ] {
            let encoded = encode_op(&op);
            assert_eq!(encoded[0], "--sec");
            assert_eq!(parse_op(&encoded[1..]), Some(op));
        }
    }

    #[test]
    fn quote_win_arg_handles_spaces_quotes_and_trailing_backslashes() {
        assert_eq!(quote_win_arg("fw"), "fw");
        assert_eq!(quote_win_arg(r"C:\Program Files\"), r#""C:\Program Files\\""#);
        assert_eq!(quote_win_arg(r#"a\"b"#), r#""a\\\"b""#);
    }

    #[test]
    fn only_windowsdefender_uris_are_allowed() {
        assert!(is_defender_uri("windowsdefender://threatsettings/"));
        assert!(is_defender_uri("windowsdefender://"));
        assert!(!is_defender_uri("https://example.com"));
        assert!(!is_defender_uri("cmd.exe"));
    }

    #[test]
    fn hvci_restart_flag_clears_when_reverted() {
        // Started On: flipping Off asks for restart, flipping back On clears it.
        assert!(!hvci_needs_restart(Some(true), Some(true)));
        assert!(hvci_needs_restart(Some(false), Some(true)));
        assert!(!hvci_needs_restart(Some(true), Some(true)));
        // Started Off: flipping On asks for restart, flipping back Off clears it.
        assert!(!hvci_needs_restart(Some(false), Some(false)));
        assert!(hvci_needs_restart(Some(true), Some(false)));
        assert!(!hvci_needs_restart(Some(false), Some(false)));
        assert!(!hvci_needs_restart(None, Some(true)));
        assert!(!hvci_needs_restart(Some(true), None));
        assert!(is_hvci_running_services(&[1, 2]));
        assert!(!is_hvci_running_services(&[1]));
        assert!(!is_hvci_running_services(&[]));
    }

    #[test]
    fn recent_detections_handles_singular_and_plural() {
        let zero = recent_detections_text(0);
        let one = recent_detections_text(1);
        let two = recent_detections_text(2);
        assert_ne!(zero, one);
        assert_ne!(one, two);
        assert!(one.contains('1') && !one.contains("(s)"));
        assert!(two.contains('2') && !two.contains("(s)"));
    }

    #[test]
    fn edge_flag_on_respects_policy_and_user_default_value() {
        use super::status::edge_flag_on;
        assert!(!edge_flag_on(Some(0), None));
        assert!(!edge_flag_on(Some(0), Some(1)));
        assert!(!edge_flag_on(Some(0), Some(0)));
        assert!(!edge_flag_on(None, Some(0)));
        assert!(edge_flag_on(None, None));
        assert!(edge_flag_on(None, Some(1)));
        assert!(edge_flag_on(Some(1), Some(1)));
        assert!(edge_flag_on(Some(1), Some(0)));
        assert!(edge_flag_on(Some(1), None));
        assert!(edge_flag_on(Some(2), Some(0)));
    }

    #[test]
    fn hkcu_default_dword_round_trips() {
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteKeyW, RegDeleteTreeW};
        struct KeyGuard(String);
        impl Drop for KeyGuard {
            fn drop(&mut self) {
                unsafe {
                    RegDeleteTreeW(HKEY_CURRENT_USER, sys::wide(&self.0).as_ptr());
                    // Remove the parent only if empty (fails harmlessly when other subkeys exist).
                    RegDeleteKeyW(HKEY_CURRENT_USER, sys::wide(r"Software\WinRust").as_ptr());
                }
            }
        }
        let key = format!(r"Software\WinRust\test-edge-smartscreen-{}", std::process::id());
        let _guard = KeyGuard(key.clone());
        assert_eq!(sys::dword(HKEY_CURRENT_USER, &key, ""), None);
        assert!(sys::set_hkcu_dword(&key, "", 0));
        assert_eq!(sys::dword(HKEY_CURRENT_USER, &key, ""), Some(0));
        assert!(sys::set_hkcu_dword(&key, "", 1));
        assert_eq!(sys::dword(HKEY_CURRENT_USER, &key, ""), Some(1));
    }
}
