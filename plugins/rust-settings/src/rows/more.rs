//! The pages with switches of Windows itself (`tweaks`): notifications, snapping, clipboard, mouse, keyboard, colours, privacy.

use super::*;
use super::category::outside;
use winrust_common::startup::{self, Scope};

const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const NOTICES: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";

fn head(text: &str) -> Row { Row::Header(text.into()) }

fn applet(title: &str, sub: &str, file: &'static str) -> Row {
    hinted(Row::Item(title.into(), String::new(), Cmd::ControlApplet(file)), sub)
}

fn link(page: usize) -> Row { hinted(Row::Item(title_of(page).into(), String::new(), Cmd::OpenPage(page)), about(page)) }

fn switch(label: &str, read: fn() -> Option<bool>, id: u8) -> Row { Row::Switch(label.into(), read, Op::Tweak(id)) }

pub(super) fn notifications() -> Vec<Row> {
    vec![
        hinted(toggle_row(tr!("rust_settings.page_notifications"), r"Software\Microsoft\Windows\CurrentVersion\PushNotifications", "ToastEnabled", 1, 1), tr!("rust_settings.notify_all")),
        hinted(switch(tr!("rust_settings.do_not_disturb"), tweaks::on::<{ tweaks::QUIET }>, tweaks::QUIET), tr!("rust_settings.do_not_disturb_2")),
        hinted(toggle_row(tr!("rust_settings.notify_sound"), NOTICES, "NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND", 1, 1), tr!("rust_settings.notify_sound_2")),
        hinted(toggle_row(tr!("rust_settings.notify_lock"), NOTICES, "NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK", 1, 1), tr!("rust_settings.notify_lock_2")),
    ].into_iter().chain(outside(tr!("rust_settings.notify_apps"), tr!("rust_settings.notify_apps_2"), "ms-settings:notifications")).collect()
}

pub(super) fn multitasking() -> Vec<Row> {
    vec![
        hinted(switch(tr!("rust_settings.snap_windows"), tweaks::on::<{ tweaks::SNAP }>, tweaks::SNAP), tr!("rust_settings.snap_windows_2")),
        toggle_row(tr!("rust_settings.snap_assist"), ADVANCED, "SnapAssist", 1, 1),
        toggle_row(tr!("rust_settings.snap_flyout"), ADVANCED, "EnableSnapAssistFlyout", 1, 1),
        toggle_row(tr!("rust_settings.snap_bar"), ADVANCED, "EnableSnapBar", 1, 1),
        toggle_row(tr!("rust_settings.snap_groups"), ADVANCED, "EnableTaskGroups", 1, 1),
        hinted(toggle_row(tr!("rust_settings.shake"), ADVANCED, "DisallowShaking", 0, 1), tr!("rust_settings.shake_2")),
    ]
}

pub(super) fn clipboard() -> Vec<Row> {
    vec![
        hinted(toggle_row(tr!("rust_settings.clip_history"), r"Software\Microsoft\Clipboard", "EnableClipboardHistory", 1, 0), tr!("rust_settings.clip_history_2")),
        hinted(Row::Item(tr!("rust_settings.clip_clear").into(), String::new(), Cmd::ClearClipboard), tr!("rust_settings.clip_clear_2")),
    ]
}

pub(super) fn mouse() -> Vec<Row> {
    vec![
        hinted(Row::Cycle(tr!("rust_settings.mouse_button").into(), tweaks::text::<{ tweaks::BUTTON }>, Op::Tweak(tweaks::BUTTON)), tr!("rust_settings.mouse_button_2")),
        hinted(Row::Slider(tr!("rust_settings.mouse_speed").into(), Dial::Tweak(tweaks::SPEED), None), tr!("rust_settings.mouse_speed_2")),
        hinted(switch(tr!("rust_settings.mouse_precision"), tweaks::on::<{ tweaks::PRECISION }>, tweaks::PRECISION), tr!("rust_settings.mouse_precision_2")),
        head(tr!("rust_settings.head_scrolling")),
        hinted(Row::Slider(tr!("rust_settings.mouse_lines").into(), Dial::Tweak(tweaks::LINES), None), tr!("rust_settings.mouse_lines_2")),
        hinted(switch(tr!("rust_settings.mouse_inactive"), tweaks::on::<{ tweaks::SCROLL_INACTIVE }>, tweaks::SCROLL_INACTIVE), tr!("rust_settings.mouse_inactive_2")),
        head(tr!("rust_settings.head_related")),
        link(POINTER_PAGE),
        applet(tr!("rust_settings.mouse_more"), tr!("rust_settings.mouse_more_2"), "main.cpl"),
    ]
}

pub(super) fn keyboard() -> Vec<Row> {
    let mut rows = vec![
        hinted(Row::Slider(tr!("rust_settings.key_delay").into(), Dial::Tweak(tweaks::DELAY), None), tr!("rust_settings.key_delay_2")),
        hinted(Row::Slider(tr!("rust_settings.key_rate").into(), Dial::Tweak(tweaks::RATE), None), tr!("rust_settings.key_rate_2")),
        head(tr!("rust_settings.head_related")),
        hinted(Row::Item(tr!("rust_settings.key_access").into(), String::new(), Cmd::OpenPage(ACCESS_KEYS_PAGE)), about(ACCESS_KEYS_PAGE)),
    ];
    rows.extend(outside(tr!("rust_settings.key_typing"), tr!("rust_settings.key_typing_2"), "ms-settings:typing"));
    rows
}

pub(super) fn autoplay() -> Vec<Row> {
    vec![
        hinted(toggle_row(tr!("rust_settings.autoplay_all"), r"Software\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers", "DisableAutoplay", 0, 0), tr!("rust_settings.autoplay_all_2")),
    ].into_iter().chain(outside(tr!("rust_settings.autoplay_defaults"), tr!("rust_settings.autoplay_defaults_2"), "ms-settings:autoplay")).collect()
}

pub(super) fn colors() -> Vec<Row> {
    let mut rows = vec![
        hinted(Row::Cycle(tr!("rust_settings.color_mode").into(), tweaks::text::<{ tweaks::MODE }>, Op::Tweak(tweaks::MODE)), tr!("rust_settings.color_mode_2")),
        hinted(toggle_row(tr!("rust_settings.dark_theme_for_apps"), PERSONALIZE, "AppsUseLightTheme", 0, 1), tr!("rust_settings.switches_light_or_dark_mode_inside_app_w")),
        hinted(toggle_row(tr!("rust_settings.dark_theme_for_the_system"), PERSONALIZE, "SystemUsesLightTheme", 0, 1), tr!("rust_settings.switches_light_or_dark_mode_for_the_task")),
        hinted(toggle_row(tr!("rust_settings.transparency_effects"), PERSONALIZE, "EnableTransparency", 1, 1), tr!("rust_settings.translucent_blur_mica_and_acrylic_behind")),
        hinted(toggle_row(tr!("rust_settings.accent_color_on_title_bars"), r"Software\Microsoft\Windows\DWM", "ColorPrevalence", 1, 0), tr!("rust_settings.tints_active_window_title_bars_and_borde")),
    ];
    rows.extend(look::colors::rows());
    rows.extend(outside(tr!("rust_settings.color_accent"), tr!("rust_settings.color_accent_2"), "ms-settings:colors"));
    rows
}

pub(super) fn themes() -> Vec<Row> {
    let mut rows = look::appearance_rows();
    look::appearance::sync_rows(&mut rows);
    look::caelestia::sync_rows(&mut rows);
    rows.push(head(tr!("rust_settings.winrust_bar_desktop")));
    rows.extend(look::personal_rows());
    rows.push(topbar_opts::tiler::row());
    crate::deskicon_rows::append(&mut rows);
    if !have::native("ms-settings:themes") { rows.retain(|r| !matches!(r, Row::Item(_, _, Cmd::ThemesPage))); }
    rows
}

pub(super) fn background() -> Vec<Row> {
    let mut rows: Vec<Row> = (0..4).map(Row::Preview).collect();
    rows.extend(backdrop::row());
    rows.extend([
        Row::Item(tr!("rust_settings.choose_a_picture").into(), String::new(), Cmd::Wallpaper),
        backdrop::fit_row(),
        Row::Cycle(tr!("rust_settings.solid_color").into(), wall::color_text, Op::DeskColor),
    ]);
    rows.extend(wall::link::rows());
    rows.extend(live::rows());
    rows
}

pub(super) fn fonts() -> Vec<Row> {
    vec![
        hinted(Row::Item(tr!("rust_settings.ui_font").into(), winrust_common::style::ui_face().to_string(), Cmd::UiFont), tr!("rust_settings.ui_font_2")),
        Row::Item(tr!("rust_settings.reset_ui_font").into(), tr!("rust_settings.default_3").into(), Cmd::ResetUiFont),
    ].into_iter().chain(outside(tr!("rust_settings.fonts_all"), tr!("rust_settings.fonts_all_2"), "ms-settings:fonts")).collect()
}

pub(super) fn date() -> Vec<Row> {
    vec![
        super::category::clock_hero(),
        applet(tr!("rust_settings.date_change"), tr!("rust_settings.date_change_2"), "timedate.cpl"),
        applet(tr!("rust_settings.date_format"), tr!("rust_settings.date_format_2"), "intl.cpl"),
    ].into_iter().chain(outside(tr!("rust_settings.date_auto"), tr!("rust_settings.date_auto_2"), "ms-settings:dateandtime")).collect()
}

pub(super) fn language() -> Vec<Row> {
    let locale = |flag: u32| {
        use windows_sys::Win32::Globalization::GetLocaleInfoEx;
        let mut b = [0u16; 160];
        let n = unsafe { GetLocaleInfoEx(std::ptr::null(), flag, b.as_mut_ptr(), b.len() as i32) };
        String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
    };
    let mut rows = vec![
        hinted(Row::Cycle(tr!("rust_settings.interface_language").into(), lang_text, Op::UiLang), tr!("rust_settings.interface_language_2")),
        head("Windows"),
        Row::Info(tr!("rust_settings.language").into(), locale(0x02)), // LOCALE_SLOCALIZEDDISPLAYNAME
        Row::Info(tr!("rust_settings.region").into(), locale(0x06)), // LOCALE_SLOCALIZEDCOUNTRYNAME
        applet(tr!("rust_settings.date_format"), tr!("rust_settings.date_format_2"), "intl.cpl"),
    ];
    rows.extend(outside(tr!("rust_settings.languages"), tr!("rust_settings.languages_2"), "ms-settings:regionlanguage"));
    rows
}

pub(super) fn game_mode() -> Vec<Row> {
    vec![hinted(toggle_row(tr!("rust_settings.page_game_mode"), r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1, 1), tr!("rust_settings.game_mode_2"))]
        .into_iter().chain(outside(tr!("rust_settings.game_graphics"), tr!("rust_settings.game_graphics_2"), "ms-settings:display-advancedgraphics")).collect()
}

pub(super) fn captures() -> Vec<Row> {
    vec![hinted(toggle_row(tr!("rust_settings.captures"), r"System\GameConfigStore", "GameDVR_Enabled", 1, 1), tr!("rust_settings.captures_2"))]
}

pub(super) fn effects() -> Vec<Row> {
    vec![
        toggle_row(tr!("rust_settings.scrollbars"), r"Control Panel\Accessibility", "DynamicScrollbars", 0, 1),
        hinted(toggle_row(tr!("rust_settings.transparency_effects"), PERSONALIZE, "EnableTransparency", 1, 1), tr!("rust_settings.translucent_blur_mica_and_acrylic_behind")),
        switch(tr!("rust_settings.animation"), tweaks::on::<{ tweaks::ANIMATION }>, tweaks::ANIMATION),
        hinted(Row::Cycle(tr!("rust_settings.message_time").into(), tweaks::text::<{ tweaks::MESSAGE_TIME }>, Op::Tweak(tweaks::MESSAGE_TIME)), tr!("rust_settings.message_time_2")),
    ]
}

pub(super) fn pointer() -> Vec<Row> {
    let mut rows = vec![
        switch(tr!("rust_settings.pointer_shadow"), tweaks::on::<{ tweaks::POINTER_SHADOW }>, tweaks::POINTER_SHADOW),
        hinted(switch(tr!("rust_settings.pointer_sonar"), tweaks::on::<{ tweaks::POINTER_SONAR }>, tweaks::POINTER_SONAR), tr!("rust_settings.pointer_sonar_2")),
        switch(tr!("rust_settings.pointer_vanish"), tweaks::on::<{ tweaks::POINTER_VANISH }>, tweaks::POINTER_VANISH),
        head(tr!("rust_settings.head_related")),
    ];
    rows.extend(outside(tr!("rust_settings.pointer_style"), tr!("rust_settings.pointer_style_2"), "ms-settings:easeofaccess-mousepointer"));
    rows.push(link(MOUSE_PAGE));
    rows
}

pub(super) fn access_keys() -> Vec<Row> {
    vec![
        hinted(switch(tr!("rust_settings.sticky_keys"), tweaks::on::<{ tweaks::STICKY }>, tweaks::STICKY), tr!("rust_settings.sticky_keys_2")),
        hinted(switch(tr!("rust_settings.filter_keys"), tweaks::on::<{ tweaks::FILTER }>, tweaks::FILTER), tr!("rust_settings.filter_keys_2")),
        hinted(switch(tr!("rust_settings.toggle_keys"), tweaks::on::<{ tweaks::TOGGLE }>, tweaks::TOGGLE), tr!("rust_settings.toggle_keys_2")),
        hinted(switch(tr!("rust_settings.access_cues"), tweaks::on::<{ tweaks::CUES }>, tweaks::CUES), tr!("rust_settings.access_cues_2")),
        toggle_row(tr!("rust_settings.print_screen"), r"Control Panel\Keyboard", "PrintScreenKeyForSnippingEnabled", 1, 1),
    ]
}

pub(super) fn general() -> Vec<Row> {
    vec![
        toggle_row(tr!("rust_settings.privacy_ads"), r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 1, 1),
        toggle_row(tr!("rust_settings.privacy_languages"), r"Control Panel\International\User Profile", "HttpAcceptLanguageOptOut", 0, 0),
        toggle_row(tr!("rust_settings.privacy_launches"), ADVANCED, "Start_TrackProgs", 1, 1),
    ].into_iter().chain(outside(tr!("rust_settings.privacy_diagnostics"), tr!("rust_settings.privacy_diagnostics_2"), "ms-settings:privacy-feedback")).collect()
}

/// A permission is there when Windows knows it and the PC has the part it is about.
pub(super) fn permissions() -> Vec<Row> {
    fn row<const ID: u8>(rows: &mut Vec<Row>, there: bool, label: &str) {
        if there && tweaks::allowed(ID).is_some() {
            rows.push(Row::Switch(label.into(), tweaks::may::<ID>, Op::Permission(ID)));
        }
    }
    let h = have::have();
    let mut rows = vec![];
    row::<0>(&mut rows, h.location, tr!("rust_settings.may_location"));
    row::<1>(&mut rows, h.camera, tr!("rust_settings.may_camera"));
    row::<2>(&mut rows, h.microphone, tr!("rust_settings.microphone"));
    row::<3>(&mut rows, h.notifications, tr!("rust_settings.page_notifications"));
    row::<4>(&mut rows, true, tr!("rust_settings.may_contacts"));
    row::<5>(&mut rows, true, tr!("rust_settings.may_calendar"));
    row::<6>(&mut rows, true, tr!("rust_settings.may_email"));
    row::<7>(&mut rows, true, tr!("rust_settings.may_documents"));
    row::<8>(&mut rows, true, tr!("rust_settings.may_pictures"));
    row::<9>(&mut rows, true, tr!("rust_settings.may_videos"));
    row::<10>(&mut rows, true, tr!("rust_settings.may_music"));
    row::<11>(&mut rows, true, tr!("rust_settings.may_downloads"));
    row::<12>(&mut rows, true, tr!("rust_settings.may_screen"));
    row::<13>(&mut rows, true, tr!("rust_settings.may_diagnostics"));
    if rows.is_empty() {
        rows.push(Row::Info(tr!("rust_settings.page_permissions").into(), tr!("rust_settings.not_available_on_this_pc").into()));
    } else {
        rows.insert(0, head(tr!("rust_settings.may_head")));
    }
    rows
}

/// Every program that starts with Windows, by name, with what it runs.
pub(super) fn startup_apps() -> Vec<Row> {
    let mut list: Vec<(String, String, bool, Cmd)> = vec![];
    for scope in [Scope::HkcuRun, Scope::HklmRun, Scope::HklmRun32] {
        let Some(path) = scope.run_path() else { continue };
        for (name, command) in startup::parse_run_values(&winrust_common::reg::values(&path)) {
            list.push((name.clone(), command, startup::is_approved(scope, &name), Cmd::Startup(scope, name)));
        }
    }
    for scope in [Scope::HkcuStartupFolder, Scope::HklmStartupFolder] {
        let Some(files) = scope.folder_path().and_then(|d| std::fs::read_dir(d).ok()) else { continue };
        for f in files.flatten() {
            let (file, path) = (f.file_name().to_string_lossy().into_owned(), f.path());
            if file.eq_ignore_ascii_case("desktop.ini") { continue; }
            let title = path.file_stem().map_or(file.clone(), |s| s.to_string_lossy().into_owned());
            list.push((title, path.to_string_lossy().into_owned(), startup::is_approved(scope, &file), Cmd::Startup(scope, file)));
        }
    }
    list.extend(startup::apps::tasks().into_iter().map(|t| (t.title.clone(), t.package.clone(), t.enabled, Cmd::StartupTask(t.key))));
    if list.is_empty() {
        return vec![Row::Info(tr!("rust_settings.page_startup").into(), tr!("rust_settings.none_found").into())];
    }
    list.sort_by_cached_key(|e| e.0.to_lowercase());
    let mut rows = vec![head(tr!("rust_settings.startup_head"))];
    rows.extend(list.into_iter().map(|(name, what, on, cmd)| {
        let hint = if what == name { "" } else { &what };
        hinted(Row::Optional(cmd, name.clone(), on), hint)
    }));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_page_is_empty_or_ends_with_a_title() {
        for rows in [notifications(), multitasking(), clipboard(), mouse(), keyboard(), autoplay(), colors(), themes(), background(), fonts(), date(), language(),
            game_mode(), captures(), effects(), pointer(), access_keys(), general(), permissions(), startup_apps()] {
            assert!(!rows.is_empty() && !matches!(rows.last(), Some(Row::Header(_))));
            assert!(rows.windows(2).all(|w| !matches!(w, [Row::Header(_), Row::Header(_)])));
        }
    }
}
