//! The names of the pages, and what the line under a name in the list of its category says.

use super::*;

pub(crate) fn title_of(page: usize) -> &'static str {
    match page {
        HOME_PAGE => tr!("rust_settings.home"),
        0 => tr!("rust_settings.display_3"),
        1 => tr!("rust_settings.sound"),
        2 => tr!("rust_settings.power"),
        NET_PAGE => tr!("rust_settings.page_adapters"),
        BT_PAGE => "Bluetooth",
        APPS_PAGE => tr!("rust_settings.page_installed_apps"),
        DEFAULT_APPS_PAGE => tr!("rust_settings.default_apps"),
        WU_PAGE => tr!("rust_settings.windows_update"),
        THEMES_PAGE => tr!("rust_settings.page_themes"),
        WALL_PAGE => tr!("rust_settings.background"),
        TOPBAR_PAGE => tr!("rust_settings.taskbar"),
        MENU_PAGE => tr!("rust_settings.explorer_context_menu"),
        SECURITY_PAGE => tr!("rust_settings.page_security"),
        SHORTCUTS_PAGE => tr!("rust_settings.shortcuts"),
        ABOUT_PAGE => tr!("rust_settings.about"),
        SYSTEM_PAGE => tr!("rust_settings.system"),
        DEVICES_PAGE => tr!("rust_settings.page_devices"),
        NETWORK_PAGE => tr!("rust_settings.page_network"),
        PERSONAL_PAGE => tr!("rust_settings.personalization"),
        PROGRAMS_PAGE => tr!("rust_settings.apps"),
        ACCOUNTS_PAGE => tr!("rust_settings.page_accounts"),
        TIME_PAGE => tr!("rust_settings.page_time"),
        GAMING_PAGE => tr!("rust_settings.page_gaming"),
        ACCESS_PAGE => tr!("rust_settings.page_accessibility"),
        PRIVACY_PAGE => tr!("rust_settings.page_privacy"),
        STORAGE_PAGE => tr!("rust_settings.storage"),
        NOTIFY_PAGE => tr!("rust_settings.page_notifications"),
        MULTITASK_PAGE => tr!("rust_settings.page_multitasking"),
        CLIPBOARD_PAGE => tr!("rust_settings.page_clipboard"),
        MOUSE_PAGE => tr!("rust_settings.page_mouse"),
        KEYBOARD_PAGE | ACCESS_KEYS_PAGE => tr!("rust_settings.page_keyboard"),
        AUTOPLAY_PAGE => tr!("rust_settings.page_autoplay"),
        WIFI_PAGE => "Wi-Fi",
        VPN_PAGE => "VPN",
        PROXY_PAGE => tr!("rust_settings.proxy"),
        HOTSPOT_PAGE => tr!("rust_settings.mobile_hotspot"),
        COLORS_PAGE => tr!("rust_settings.page_colors"),
        START_PAGE => tr!("rust_settings.page_start"),
        EXPLORER_PAGE => tr!("rust_settings.page_explorer"),
        FONTS_PAGE => tr!("rust_settings.page_fonts"),
        STARTUP_PAGE => tr!("rust_settings.page_startup"),
        DATE_PAGE => tr!("rust_settings.page_date"),
        LANGUAGE_PAGE => tr!("rust_settings.page_language"),
        GAME_MODE_PAGE => tr!("rust_settings.page_game_mode"),
        CAPTURES_PAGE => tr!("rust_settings.page_captures"),
        EFFECTS_PAGE => tr!("rust_settings.page_effects"),
        POINTER_PAGE => tr!("rust_settings.page_pointer"),
        GENERAL_PAGE => tr!("rust_settings.page_general"),
        PERMISSIONS_PAGE => tr!("rust_settings.page_permissions"),
        LOCK_PAGE => tr!("rust_settings.page_lock"),
        _ => "",
    }
}

pub(crate) fn about(page: usize) -> &'static str {
    match page {
        0 => tr!("rust_settings.about_display"),
        1 => tr!("rust_settings.about_sound"),
        2 if have::have().battery => tr!("rust_settings.about_power_battery"),
        2 => tr!("rust_settings.about_power"),
        NET_PAGE => tr!("rust_settings.about_adapters"),
        BT_PAGE => tr!("rust_settings.about_bluetooth"),
        APPS_PAGE => tr!("rust_settings.about_installed_apps"),
        DEFAULT_APPS_PAGE => tr!("rust_settings.about_default_apps"),
        THEMES_PAGE => tr!("rust_settings.about_themes"),
        WALL_PAGE => tr!("rust_settings.about_background"),
        TOPBAR_PAGE => tr!("rust_settings.about_taskbar"),
        MENU_PAGE => tr!("rust_settings.about_context_menu"),
        SECURITY_PAGE if !crate::have::have().defender => tr!("rust_settings.about_security_2"),
        SECURITY_PAGE => tr!("rust_settings.about_security"),
        SHORTCUTS_PAGE => tr!("rust_settings.about_shortcuts"),
        ABOUT_PAGE => tr!("rust_settings.about_about"),
        STORAGE_PAGE => tr!("rust_settings.about_storage"),
        NOTIFY_PAGE => tr!("rust_settings.about_notifications"),
        MULTITASK_PAGE => tr!("rust_settings.about_multitasking"),
        CLIPBOARD_PAGE => tr!("rust_settings.about_clipboard"),
        MOUSE_PAGE => tr!("rust_settings.about_mouse"),
        KEYBOARD_PAGE => tr!("rust_settings.about_keyboard"),
        AUTOPLAY_PAGE => tr!("rust_settings.about_autoplay"),
        WIFI_PAGE => tr!("rust_settings.about_wifi"),
        VPN_PAGE => tr!("rust_settings.about_vpn"),
        PROXY_PAGE => tr!("rust_settings.about_proxy"),
        HOTSPOT_PAGE => tr!("rust_settings.about_hotspot"),
        COLORS_PAGE => tr!("rust_settings.about_colors"),
        START_PAGE => tr!("rust_settings.about_start"),
        EXPLORER_PAGE => tr!("rust_settings.about_explorer"),
        FONTS_PAGE => tr!("rust_settings.about_fonts"),
        STARTUP_PAGE => tr!("rust_settings.about_startup"),
        DATE_PAGE => tr!("rust_settings.about_date"),
        LANGUAGE_PAGE => tr!("rust_settings.about_language"),
        GAME_MODE_PAGE => tr!("rust_settings.about_game_mode"),
        CAPTURES_PAGE => tr!("rust_settings.about_captures"),
        EFFECTS_PAGE => tr!("rust_settings.about_effects"),
        POINTER_PAGE => tr!("rust_settings.about_pointer"),
        ACCESS_KEYS_PAGE => tr!("rust_settings.about_access_keys"),
        GENERAL_PAGE => tr!("rust_settings.about_general"),
        PERMISSIONS_PAGE => tr!("rust_settings.about_permissions"),
        LOCK_PAGE => tr!("rust_settings.about_lock"),
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_a_name_and_every_page_of_a_category_says_what_it_is_for() {
        for page in 0..PAGES {
            assert!(!title_of(page).is_empty(), "page {page}");
            assert_eq!(about(page).is_empty(), tree::NODES[page].up == tree::TOP, "page {page}");
        }
    }
}
