//! The pages of the sidebar: a list of the pages under each, with what this PC has. What only Windows' own Settings can do
//! is a row that opens it there.

use super::*;

/// The row that opens `page`.
fn link(page: usize) -> Option<Row> {
    page_visible(page).then(|| hinted(Row::Item(title_of(page).into(), String::new(), Cmd::OpenPage(page)), about(page)))
}

/// The row that opens Windows' own page at `uri`; None when it cannot be opened.
pub(super) fn outside(title: &str, sub: &str, uri: &'static str) -> Option<Row> {
    have::native(uri).then(|| hinted(Row::Item(title.into(), String::new(), Cmd::NativeSettings(uri)), sub))
}

pub(super) fn rows(page: usize) -> Vec<Row> {
    let h = have::have();
    let list: Vec<Option<Row>> = match page {
        HOME_PAGE => return home(),
        SYSTEM_PAGE => vec![
            Some(device_hero()),
            link(0), link(1), link(NOTIFY_PAGE), link(2), link(STORAGE_PAGE), link(MULTITASK_PAGE),
            outside(tr!("rust_settings.out_activation"), tr!("rust_settings.out_activation_2"), "ms-settings:activation"),
            outside(tr!("rust_settings.out_troubleshoot"), tr!("rust_settings.out_troubleshoot_2"), "ms-settings:troubleshoot"),
            outside(tr!("rust_settings.out_recovery"), tr!("rust_settings.out_recovery_2"), "ms-settings:recovery"),
            outside(tr!("rust_settings.out_remote"), tr!("rust_settings.out_remote_2"), "ms-settings:remotedesktop"),
            link(CLIPBOARD_PAGE),
            outside(tr!("rust_settings.out_features"), tr!("rust_settings.out_features_2"), "ms-settings:optionalfeatures"),
            link(ABOUT_PAGE),
        ],
        DEVICES_PAGE => vec![
            link(BT_PAGE),
            h.printers.then(|| outside(tr!("rust_settings.out_printers"), tr!("rust_settings.out_printers_2"), "ms-settings:printers")).flatten(),
            h.camera.then(|| outside(tr!("rust_settings.out_cameras"), tr!("rust_settings.out_cameras_2"), "ms-settings:camera")).flatten(),
            link(MOUSE_PAGE), link(KEYBOARD_PAGE), link(SHORTCUTS_PAGE), link(AUTOPLAY_PAGE),
        ],
        NETWORK_PAGE => vec![
            Some(net_hero()),
            link(WIFI_PAGE), link(VPN_PAGE), link(HOTSPOT_PAGE),
            have::wireless().then(|| hinted(Row::Switch(tr!("rust_settings.airplane_mode").into(), air_on, Op::Air), tr!("rust_settings.about_airplane"))),
            link(PROXY_PAGE), link(NET_PAGE),
        ],
        PERSONAL_PAGE => (0..4).map(|i| Some(Row::Preview(i)))
            .chain([link(WALL_PAGE), link(COLORS_PAGE), link(THEMES_PAGE), link(LOCK_PAGE), link(START_PAGE), link(TOPBAR_PAGE), link(EXPLORER_PAGE), link(MENU_PAGE), link(FONTS_PAGE)]).collect(),
        PROGRAMS_PAGE => vec![link(APPS_PAGE), link(DEFAULT_APPS_PAGE), link(STARTUP_PAGE)],
        ACCOUNTS_PAGE => vec![
            Some(Row::Hero(Hero::Account, winrust_common::account::display_name().into(), account_kind())),
            outside(tr!("rust_settings.out_info"), tr!("rust_settings.out_info_2"), "ms-settings:yourinfo"),
            outside(tr!("rust_settings.out_sign_in"), tr!("rust_settings.out_sign_in_2"), "ms-settings:signinoptions"),
            outside(tr!("rust_settings.out_users"), tr!("rust_settings.out_users_2"), "ms-settings:otherusers"),
            Some(hinted(Row::Item(tr!("rust_settings.out_user_accounts").into(), String::new(), Cmd::ControlApplet("nusrmgr.cpl")), tr!("rust_settings.out_user_accounts_2"))),
        ],
        TIME_PAGE => vec![Some(clock_hero()), link(DATE_PAGE), link(LANGUAGE_PAGE)],
        GAMING_PAGE => vec![link(GAME_MODE_PAGE), link(CAPTURES_PAGE)],
        ACCESS_PAGE => vec![
            head(tr!("rust_settings.head_vision")),
            outside(tr!("rust_settings.out_text_size"), tr!("rust_settings.out_text_size_2"), "ms-settings:easeofaccess-display"),
            link(EFFECTS_PAGE), link(POINTER_PAGE),
            outside(tr!("rust_settings.out_magnifier"), tr!("rust_settings.out_magnifier_2"), "ms-settings:easeofaccess-magnifier"),
            outside(tr!("rust_settings.out_filters"), tr!("rust_settings.out_filters_2"), "ms-settings:easeofaccess-colorfilter"),
            outside(tr!("rust_settings.out_contrast"), tr!("rust_settings.out_contrast_2"), "ms-settings:easeofaccess-highcontrast"),
            outside(tr!("rust_settings.out_narrator"), tr!("rust_settings.out_narrator_2"), "ms-settings:easeofaccess-narrator"),
            head(tr!("rust_settings.head_hearing")),
            outside(tr!("rust_settings.out_audio"), tr!("rust_settings.out_audio_2"), "ms-settings:easeofaccess-audio"),
            outside(tr!("rust_settings.out_captions"), tr!("rust_settings.out_captions_2"), "ms-settings:easeofaccess-closedcaptioning"),
            head(tr!("rust_settings.head_interaction")),
            link(ACCESS_KEYS_PAGE),
            outside(tr!("rust_settings.out_mouse_keys"), tr!("rust_settings.out_mouse_keys_2"), "ms-settings:easeofaccess-mouse"),
        ],
        PRIVACY_PAGE => vec![
            head(tr!("rust_settings.security")),
            link(SECURITY_PAGE),
            head(tr!("rust_settings.head_windows_permissions")),
            link(GENERAL_PAGE),
            head(tr!("rust_settings.head_app_permissions")),
            link(PERMISSIONS_PAGE),
        ],
        _ => vec![],
    };
    let mut rows: Vec<Row> = list.into_iter().flatten().collect();
    drop_empty_sections(&mut rows);
    rows
}

fn head(text: &str) -> Option<Row> { Some(Row::Header(text.into())) }

fn sub(row: Row) -> Row { Row::Sub(Box::new(row)) }

/// The first page: the PC and its network, its look, and the settings used lately with the ones used most.
fn home() -> Vec<Row> {
    let mut rows = vec![home_hero(), Row::Title(tr!("rust_settings.home_welcome").into(), tr!("rust_settings.home_personalize_2").into())];
    // the line of the gallery that the look in use is in
    let line = winrust_common::style::ALL.iter().position(|&s| s == winrust_common::style::style()).unwrap_or(0) / look::GALLERY_COLS * 2;
    rows.extend([0, 1].map(|k| sub(Row::Styles(line as u8 + k))));
    rows.push(sub(Row::Cycle(tr!("rust_settings.color_mode").into(), || tweaks::text::<{ tweaks::MODE }>(), Op::Tweak(tweaks::MODE))));
    rows.push(sub(Row::Item(tr!("rust_settings.home_browse").into(), String::new(), Cmd::OpenPage(PERSONAL_PAGE))));
    rows.push(Row::Aside);
    rows.push(Row::Title(tr!("rust_settings.home_recommended").into(), tr!("rust_settings.home_recommended_2").into()));
    let mut list = recent();
    for page in [0, 1, TOPBAR_PAGE, APPS_PAGE, STARTUP_PAGE, NOTIFY_PAGE] {
        if !list.contains(&page) { list.push(page); }
    }
    rows.extend(list.into_iter().filter(|&p| page_visible(p)).take(6).map(|p| sub(Row::Item(title_of(p).into(), String::new(), Cmd::OpenPage(p)))));
    rows
}

/// `device_hero` with the network beside it: the lines are the model, the network, its state and whether it is up.
fn home_hero() -> Row {
    let (Row::Hero(_, name, model), Row::Hero(_, net, state)) = (device_hero(), net_hero()) else { unreachable!() };
    let up = netdata::get().is_some_and(|d| d.adapters.iter().any(|a| a.up));
    Row::Hero(Hero::Home, name, format!("{model}\n{net}\n{state}\n{}", up as u8))
}

/// The name of the PC and its model.
pub(super) fn device_hero() -> Row {
    let model = ["SystemManufacturer", "SystemProductName"].iter()
        .filter_map(|n| sys::string(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\BIOS", n))
        .map(|s| s.trim().to_string())
        // what a mainboard says that nobody filled in
        .filter(|s| !s.is_empty() && !["to be filled", "default string", "system manufacturer", "system product name", "o.e.m."].iter().any(|no| s.to_lowercase().contains(no)))
        .collect::<Vec<_>>().join(" ");
    Row::Hero(Hero::Device, std::env::var("COMPUTERNAME").unwrap_or_default(), model)
}

/// The connection in use.
fn net_hero() -> Row {
    let Some(data) = netdata::get() else { return Row::Hero(Hero::Net, tr!("rust_settings.loading").into(), String::new()) };
    let Some(up) = data.adapters.iter().filter(|a| a.up).min_by_key(|a| a.internet != Some(true)) else {
        return Row::Hero(Hero::Net, tr!("rust_settings.not_connected").into(), tr!("rust_settings.no_internet").into());
    };
    let name = if up.wifi { data.networks.iter().find(|n| n.connected).map(|n| n.ssid.clone()) } else { None }.unwrap_or_else(|| up.name.clone());
    Row::Hero(Hero::Net, name, up.status())
}

pub(super) fn clock_hero() -> Row { Row::Hero(Hero::Clock, String::new(), time_zone()) }

/// The name Windows shows for the time zone, in its own language.
pub(super) fn time_zone() -> String {
    use windows_sys::Win32::System::Time::{DYNAMIC_TIME_ZONE_INFORMATION, GetDynamicTimeZoneInformation};
    let mut z: DYNAMIC_TIME_ZONE_INFORMATION = unsafe { std::mem::zeroed() };
    let summer = unsafe { GetDynamicTimeZoneInformation(&mut z) } == 2;
    let name = if summer { &z.DaylightName } else { &z.StandardName };
    let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    String::from_utf16_lossy(&name[..end])
}

/// Whether the signed-in user is an administrator, also while this program runs without those rights.
fn account_kind() -> String {
    use windows_sys::Win32::{Security::{GetTokenInformation, TOKEN_QUERY, TokenElevationType}, System::Threading::{GetCurrentProcess, OpenProcessToken}, UI::Shell::IsUserAnAdmin};
    let (mut token, mut kind, mut n) = (std::ptr::null_mut(), 1i32, 0u32); // 1: a token that was not split in two
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) != 0 {
            GetTokenInformation(token, TokenElevationType, (&raw mut kind).cast(), 4, &mut n);
            CloseHandle(token);
        }
        if kind != 1 || IsUserAnAdmin() != 0 { tr!("rust_settings.administrator") } else { tr!("rust_settings.standard_user") }.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_visible_page_is_in_the_list_of_its_category() {
        for category in tree::SIDEBAR.into_iter().filter(|&c| c != WU_PAGE) {
            let rows = rows(category);
            let listed: Vec<usize> = rows.iter().filter_map(|r| match layout::plain(r) { Row::Item(_, _, Cmd::OpenPage(p)) => Some(*p), _ => None }).collect();
            for page in (0..PAGES).filter(|&p| tree::parent(p) == Some(category)) {
                assert_eq!(listed.contains(&page), page_visible(page), "page {page}");
            }
            assert!(!matches!(rows.last(), Some(Row::Header(_))));
        }
    }
}
