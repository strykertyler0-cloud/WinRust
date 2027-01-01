//! The parts of the Security page: a list of what this PC really has, each opens its own rows.

use super::defender::{def_snapshot, read_defender, read_threats};
use super::ops::hvci_needs_restart;
use super::status::{fw_domain, fw_private, fw_public, health_code, hvci_on, hvci_running, smartscreen_on};
use super::*;
use crate::have::{Have, have};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SecView {
    Home,
    Threats,
    Firewall,
    AppBrowser,
    Device,
    History,
}

const VIEWS: [SecView; 5] = [SecView::Threats, SecView::Firewall, SecView::AppBrowser, SecView::Device, SecView::History];

pub(crate) fn is_home() -> bool { VIEW.get() == SecView::Home }
pub(crate) fn close_view() { VIEW.set(SecView::Home); }
pub(crate) fn show(v: SecView) { VIEW.set(v); }

/// Microsoft Defender's own parts go with it: another antivirus has its own settings.
fn there(v: SecView, h: &Have) -> bool {
    match v {
        SecView::Threats | SecView::AppBrowser | SecView::History => h.defender,
        SecView::Firewall => h.firewall,
        SecView::Home | SecView::Device => true,
    }
}

fn title_of(v: SecView) -> &'static str {
    match v {
        SecView::Home => tr!("rust_settings.security"),
        SecView::Threats => tr!("rust_settings.virus_threat_protection"),
        SecView::Firewall => tr!("rust_settings.firewall_network_protection"),
        SecView::AppBrowser => tr!("rust_settings.app_browser_control"),
        SecView::Device => tr!("rust_settings.device_security"),
        SecView::History => tr!("rust_settings.protection_history"),
    }
}

pub(crate) fn glyph(v: SecView) -> &'static str {
    match v {
        SecView::Home | SecView::Threats => "\u{EA18}",
        SecView::Firewall => "\u{EC05}",
        SecView::AppBrowser => "\u{E737}",
        SecView::Device => "\u{E950}",
        SecView::History => "\u{E81C}",
    }
}

/// The name under the page's title; none on the list itself.
pub(crate) fn trail() -> Vec<String> {
    if is_home() { vec![] } else { vec![title_of(VIEW.get()).into()] }
}

/// The titles of the views, for the search.
pub(crate) fn view_titles() -> Vec<String> {
    VIEWS.into_iter().filter(|&v| there(v, have())).map(|v| title_of(v).into()).collect()
}

/// Opens the view with this title.
pub(crate) fn open_view(title: &str) {
    if let Some(v) = VIEWS.into_iter().find(|&v| title_of(v) == title) { VIEW.set(v); }
}

pub(super) fn recent_detections_text(n: usize) -> String {
    match n {
        0 => tr!("rust_settings.no_recent_detections").to_string(),
        1 => tr!("rust_settings.k_1_recent_detection").to_string(),
        n => trf!("rust_settings.recent_detections", n),
    }
}

/// How the part `v` is doing, in one line.
fn status(v: SecView) -> String {
    let fine = tr!("rust_settings.no_action_needed");
    match v {
        SecView::Threats => {
            if def_snapshot().is_none() { read_defender(); }
            // Windows' own verdict counts another antivirus too: Defender's real-time protection is off next to it
            let ok = health_code(4).map_or(def_snapshot().and_then(|d| d.realtime).unwrap_or(true), |c| c == 0);
            if ok { fine } else { tr!("rust_settings.action_needed") }.into()
        }
        SecView::Firewall => {
            let on = [fw_domain(), fw_private(), fw_public()].iter().all(|x| *x != Some(false));
            if on && health_code(1).is_none_or(|c| c == 0) { fine } else { tr!("rust_settings.one_or_more_profiles_are_off") }.into()
        }
        SecView::AppBrowser => if smartscreen_on() == Some(false) {
            tr!("rust_settings.smartscreen_for_apps_is_off")
        } else if edge_smartscreen_on() == Some(false) {
            tr!("rust_settings.smartscreen_for_microsoft_edge_is_off")
        } else if pua_on() == Some(false) {
            tr!("rust_settings.potentially_unwanted_app_blocking_is_off")
        } else {
            fine
        }.into(),
        SecView::History => {
            let n = THREATS.lock().unwrap().as_ref().map(Vec::len);
            if n.is_none() { read_threats(); }
            n.map_or_else(|| tr!("rust_settings.view_latest_protection_actions").into(), recent_detections_text)
        }
        SecView::Home | SecView::Device => if hvci_needs_restart(hvci_on(), hvci_running()) {
            tr!("rust_settings.restart_required_for_memory_integrity")
        } else {
            tr!("rust_settings.view_status_and_hardware_security")
        }.into(),
    }
}

/// The list the page starts with.
pub(super) fn home_rows() -> Vec<Row> {
    let h = have();
    let mut rows: Vec<Row> = VIEWS.into_iter().filter(|&v| there(v, h))
        .map(|v| Row::Hint(Box::new(Row::Item(title_of(v).into(), String::new(), Cmd::SecView(v))), status(v))).collect();
    if h.security_center {
        let outside = |title: &str, sub: &str, uri| hinted(Row::Item(title.into(), String::new(), Cmd::DefenderUri(uri)), sub);
        rows.push(outside(tr!("rust_settings.account_protection"), tr!("rust_settings.manage_sign_in_and_account_security"), "windowsdefender://account/"));
        rows.push(outside(tr!("rust_settings.device_performance_health"), tr!("rust_settings.check_device_health_and_updates"), "windowsdefender://perfhealth/"));
    }
    rows
}
