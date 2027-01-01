//! Window state (`App`), thread-local UI state, page indices, layout constants, and custom message IDs.

use crate::{display, ext, sidebar, types::*};
use std::cell::RefCell;

pub(crate) const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
pub(crate) const STORAGE_SENSE: &str = r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy";
pub(crate) const NT: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

pub(crate) const CONFIRM_SECS: u32 = 15;
pub(crate) const WM_MOUSELEAVE: u32 = 0x02A3; // not in windows-sys' enabled modules

pub(crate) const PICK_ROW: i32 = 36;
pub(crate) const PICK_MAX: usize = 8;

#[derive(Default)]
pub(crate) struct App {
    pub(crate) pages: Vec<Page>,
    pub(crate) page: usize,
    pub(crate) filled: Vec<usize>, // the pages read after the start, see FILL_TIMER
    pub(crate) dpi: i32,
    pub(crate) fonts: [isize; 7], // see refresh_fonts
    pub(crate) fonts_dpi: i32,    // the dpi the fonts were made for (remade after a display scale change)
    pub(crate) mono: bool,        // the fonts are the monospace ones of the terminal/tiling styles
    pub(crate) pending: u32,      // seconds left to confirm a display change; 0 = nothing to confirm
    pub(crate) drag: Option<Drag>,
    pub(crate) thumb: Option<i32>, // the scroll thumb is held: the pointer's distance from its top
    pub(crate) scroll: i32,       // how far the rows are scrolled up, logical px
    pub(crate) nav_scroll: i32,   // how far the sidebar is scrolled up, logical px
    pub(crate) hover: Option<usize>, // the clickable row under the pointer
    pub(crate) keyed: Option<usize>, // the one Tab went to, see keys.rs
    pub(crate) nav_hover: Option<sidebar::Nav>,
    pub(crate) crumb: Option<usize>, // the name above the page the pointer is on, see titlebar.rs
    pub(crate) nav_query: String, // what the search field looks for
    pub(crate) hit: Option<usize>, // the line of its list the pointer or an arrow key is on
    pub(crate) back: Vec<usize>, // the pages before this one
    pub(crate) prompt: Option<Prompt>, // the bottom bar asks for a Wi-Fi password or a hidden network's name
    pub(crate) edit: isize,            // its text field (HWND), 0 when no prompt
    pub(crate) app_query: String,      // lowercase search text on the Apps page
    pub(crate) app_query_auto: bool,   // pre-filled from CLI/reopen: fall back to full list if nothing matches (#3923)
    pub(crate) found: Option<(String, String)>, // the row (section, label) a search result opened: it is marked
    pub(crate) msg: Option<String>,    // a Wi-Fi status shown in the bottom bar
    pub(crate) connecting: Option<(String, String, bool)>, // (SSID, profile, profile made just now): waiting for the result
    pub(crate) ticks: u32,             // network refreshes since start: every 8th also scans
    pub(crate) pick: Option<Pick>,     // an open drop-down list of values
    pub(crate) arr: Option<ArrDrag>,   // a display of the arrangement picture is being dragged
    pub(crate) layout: Vec<display::Mon>, // the displays as the picture shows them
    pub(crate) armed: Option<String>,  // the row (by label or a video's path) whose destructive action waits for a second click
    pub(crate) apps: Option<Vec<ext::App>>, // the installed programs, read when the page opens
}

thread_local! { pub(crate) static APP: RefCell<App> = RefCell::new(App::default()) }

pub(crate) const PAGES: usize = 52;

// The pages by number, see `tree::NODES`. 0 is Display, 1 Sound, 2 Power.
pub(crate) const NET_PAGE: usize = 3; // adapters, IP and DNS
pub(crate) const BT_PAGE: usize = 4;
pub(crate) const APPS_PAGE: usize = 5;
pub(crate) const DEFAULT_APPS_PAGE: usize = 6;
pub(crate) const WU_PAGE: usize = 7;
pub(crate) const THEMES_PAGE: usize = 8;
pub(crate) const WALL_PAGE: usize = 9;
pub(crate) const TOPBAR_PAGE: usize = 10;
pub(crate) const MENU_PAGE: usize = 11;
pub(crate) const SECURITY_PAGE: usize = 12;
pub(crate) const SHORTCUTS_PAGE: usize = 13;
pub(crate) const ABOUT_PAGE: usize = 14;
// the categories of the sidebar
pub(crate) const SYSTEM_PAGE: usize = 15;
pub(crate) const DEVICES_PAGE: usize = 16;
pub(crate) const NETWORK_PAGE: usize = 17;
pub(crate) const PERSONAL_PAGE: usize = 18;
pub(crate) const PROGRAMS_PAGE: usize = 19;
pub(crate) const ACCOUNTS_PAGE: usize = 20;
pub(crate) const TIME_PAGE: usize = 21;
pub(crate) const GAMING_PAGE: usize = 22;
pub(crate) const ACCESS_PAGE: usize = 23;
pub(crate) const PRIVACY_PAGE: usize = 24;
// the other pages under them
pub(crate) const STORAGE_PAGE: usize = 25;
pub(crate) const NOTIFY_PAGE: usize = 26;
pub(crate) const MULTITASK_PAGE: usize = 27;
pub(crate) const CLIPBOARD_PAGE: usize = 28;
pub(crate) const MOUSE_PAGE: usize = 29;
pub(crate) const KEYBOARD_PAGE: usize = 30;
pub(crate) const AUTOPLAY_PAGE: usize = 31;
pub(crate) const WIFI_PAGE: usize = 32;
pub(crate) const VPN_PAGE: usize = 33;
pub(crate) const PROXY_PAGE: usize = 34;
pub(crate) const HOTSPOT_PAGE: usize = 35;
pub(crate) const COLORS_PAGE: usize = 36;
pub(crate) const START_PAGE: usize = 37;
pub(crate) const EXPLORER_PAGE: usize = 38;
pub(crate) const FONTS_PAGE: usize = 39;
pub(crate) const STARTUP_PAGE: usize = 40;
pub(crate) const DATE_PAGE: usize = 41;
pub(crate) const LANGUAGE_PAGE: usize = 42;
pub(crate) const GAME_MODE_PAGE: usize = 43;
pub(crate) const CAPTURES_PAGE: usize = 44;
pub(crate) const EFFECTS_PAGE: usize = 45;
pub(crate) const POINTER_PAGE: usize = 46;
pub(crate) const ACCESS_KEYS_PAGE: usize = 47;
pub(crate) const GENERAL_PAGE: usize = 48;
pub(crate) const PERMISSIONS_PAGE: usize = 49;
pub(crate) const LOCK_PAGE: usize = 50;
pub(crate) const HOME_PAGE: usize = 51; // the first one

/// The pages made of what `netdata` reads.
pub(crate) const NET_PAGES: [usize; 6] = [NETWORK_PAGE, NET_PAGE, WIFI_PAGE, VPN_PAGE, PROXY_PAGE, HOTSPOT_PAGE];

pub(crate) fn is_net(page: usize) -> bool { NET_PAGES.contains(&page) }

thread_local! { pub(crate) static EXPANDED: RefCell<Option<String>> = const { RefCell::new(None) } } // the adapter whose details show
thread_local! { pub(crate) static RADIO: std::cell::Cell<Option<(bool, bool)>> = const { std::cell::Cell::new(None) } }

/// The order of the installed programs; a click on "Sort by" goes to the next one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AppOrder { Name, Date, Size }

impl AppOrder {
    pub(crate) fn next(self) -> Self {
        match self { Self::Name => Self::Date, Self::Date => Self::Size, Self::Size => Self::Name }
    }
}

pub(crate) static APP_ORDER: std::sync::Mutex<AppOrder> = std::sync::Mutex::new(AppOrder::Name);

pub(crate) const CARD_H: i32 = 68; // a row: a card of its own
pub(crate) const ROW_H: i32 = 52; // one slot of a picture (the displays, the styles) or of a list that is edited in place
pub(crate) const INFO_H: i32 = 40; // a plain fact; several stand in one card
pub(crate) const WIFI_H: i32 = 60;
pub(crate) const HEAD_ROW: i32 = 48; // a section title above its cards
pub(crate) const HERO_H: i32 = 97; // the device or the account at the top of its page
pub(crate) const GAP: i32 = 4; // between two cards
pub(crate) const COLUMN_GAP: i32 = 10; // between the two columns of Home
pub(crate) const TITLE_H: i32 = 106; // the heading inside a card of Home
pub(crate) const PAD: i32 = 16; // inside a card, left and right
pub(crate) const TEXT_X: i32 = 56; // where the text of a row with an icon starts
pub(crate) const DETAIL_H: i32 = 34; // an expanded detail line of the Right-click menu page
pub(crate) const SIDE_BTN: i32 = 34; // the button at the right end of a row: a folder or a trash can
pub(crate) const DETAIL_INDENT: i32 = 40; // its extra left indent
pub(crate) const HEAD: i32 = 110; // the strip above the page: the title bar and the page's title
pub(crate) const ROWS_TOP: i32 = 122;
pub(crate) const COL_MAX: i32 = 1000;
pub(crate) const SIDE: i32 = 300; // the sidebar

pub(crate) const FILL_TIMER: usize = 6;
pub(crate) const MSG_TIMER: usize = 5;
pub(crate) const MSG_MS: u32 = 2500;

pub(crate) const WM_NOTE: u32 = 0x8000 + 3; // WM_APP + 3: lParam is a Box<String> for the bottom bar
pub(crate) const WM_REFRESH: u32 = 0x8000 + 4; // WM_APP + 4: a thread finished, read the page again

pub(crate) const WM_NAV_KEY: u32 = 0x8000 + 6; // WM_APP + 6: Enter, Esc or an arrow in the sidebar's search (wParam = the key)
pub(crate) const WM_EDIT_KEY: u32 = 0x8000 + 2; // WM_APP + 2: Enter or Esc in the prompt's field (wParam = the key)
pub(crate) const APP_SEARCH: i32 = 101;
pub(crate) const EM_LIMITTEXT: u32 = 0xC5;
pub(crate) const EM_SETSEL: u32 = 0xB1;
pub(crate) const EM_SETMARGINS: u32 = 0xD3;
