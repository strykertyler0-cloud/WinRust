//! The parts of the Taskbar page: a list of them first, each opens its own rows.

use super::*;
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TopbarView {
    Home,
    Taskbar,
    Island,
    Position,
    Buttons,
    Windows,
    Shots,
    Clock,
    More,
    Enhancements,
    BarMenu,
}

const VIEWS: [TopbarView; 9] = [
    TopbarView::Taskbar,
    TopbarView::Buttons,
    TopbarView::Position,
    TopbarView::Clock,
    TopbarView::Windows,
    TopbarView::Island,
    TopbarView::Shots,
    TopbarView::More,
    TopbarView::Enhancements,
];

thread_local! {
    static VIEW: Cell<TopbarView> = const { Cell::new(TopbarView::Home) };
    static INDEX: RefCell<Vec<(String, Vec<Row>)>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn current_view() -> TopbarView { VIEW.get() }
pub(crate) fn is_home() -> bool { VIEW.get() == TopbarView::Home }
pub(crate) fn show(v: TopbarView) { VIEW.set(v); }
pub(crate) fn go_home() { VIEW.set(TopbarView::Home); }

/// The view above the one shown: the bar menu's editor is opened from "Theme & editors".
fn above() -> TopbarView { if VIEW.get() == TopbarView::BarMenu { TopbarView::More } else { TopbarView::Home } }

pub(crate) fn close_view() { VIEW.set(above()); }

fn island_state() -> &'static str {
    if read_opt("topbar-island.txt") == 0 {
        tr!("rust_settings.off_4")
    } else if read_opt("topbar-island-notch.txt") != 0 {
        tr!("rust_settings.notch")
    } else {
        tr!("rust_settings.floating")
    }
}

/// The name of a view and what it is about.
fn about(v: TopbarView) -> (&'static str, &'static str) {
    match v {
        TopbarView::Home => (tr!("rust_settings.taskbar"), ""),
        TopbarView::Taskbar => (tr!("rust_settings.taskbar_2"), tr!("rust_settings.position_auto_hide_size_opacity_layout_a")),
        TopbarView::Island => (tr!("rust_settings.dynamic_island"), tr!("rust_settings.shape_resting_look_alerts_stats_and_anim")),
        TopbarView::Position => (tr!("rust_settings.position_size"), tr!("rust_settings.icon_sizes_spacing_running_mark_text_and")),
        TopbarView::Buttons => (tr!("rust_settings.buttons_widgets"), tr!("rust_settings.search_start_layout_power_buttons_tray_a")),
        TopbarView::Windows => (tr!("rust_settings.windows_alerts"), tr!("rust_settings.monitors_previews_wheel_alt_tab_and_noti")),
        TopbarView::Shots => (tr!("rust_settings.screenshots"), tr!("rust_settings.prtsc_hotkey_magnifier_format_and_sound")),
        TopbarView::Clock => (tr!("rust_settings.clock"), tr!("rust_settings.k_12_24_h_time_date_format_seconds_weekday")),
        TopbarView::Enhancements => (enhancements::title(), tr!("rust_settings.f1_previews_folders_extensions_and_pasti")),
        TopbarView::More => (tr!("rust_settings.theme_editors"), tr!("rust_settings.colors_dimming_looks_bar_menu_hotkeys_an")),
        TopbarView::BarMenu => (tr!("rust_settings.bar_menu"), ""),
    }
}

/// The icon of the row that opens a view.
pub(crate) fn glyph(v: TopbarView) -> &'static str {
    match v {
        TopbarView::Home | TopbarView::Taskbar => "\u{E90E}",
        TopbarView::Island => "\u{E9D9}",
        TopbarView::Position => "\u{E740}",
        TopbarView::Buttons => "\u{E8A9}",
        TopbarView::Windows => "\u{E7C4}",
        TopbarView::Shots => "\u{E722}",
        TopbarView::Clock => "\u{E823}",
        TopbarView::Enhancements => "\u{E9E9}",
        TopbarView::More | TopbarView::BarMenu => "\u{E771}",
    }
}

/// The names under the page's title, from the outside in; none on the list itself.
pub(crate) fn trail() -> Vec<String> {
    let name = |v| about(v).0.to_string();
    match VIEW.get() {
        TopbarView::Home => vec![],
        v if above() == TopbarView::Home => vec![name(v)],
        v => vec![name(above()), name(v)],
    }
}

/// The list the page starts with.
pub(super) fn home_rows() -> Vec<Row> {
    VIEWS.iter().map(|&v| {
        let (title, sub) = about(v);
        let value = if v == TopbarView::Island { island_state() } else { "" };
        hinted(Row::Item(title.into(), value.into(), Cmd::BarView(v)), sub)
    }).collect()
}

/// Reads the rows of every view for the search. Which rows a view has depends on the options, so each new search reads them again.
pub(crate) fn refresh_index() {
    INDEX.set(VIEWS.iter().map(|&v| (about(v).0.to_string(), sections::rows_for(v))).collect());
}

/// The title and the rows of every view, as the search saw them last.
pub(crate) fn with_index<R>(f: impl FnOnce(&[(String, Vec<Row>)]) -> R) -> R {
    if INDEX.with_borrow(Vec::is_empty) { refresh_index(); }
    INDEX.with_borrow(|v| f(v))
}

pub(crate) fn open_view(title: &str) {
    if let Some(&v) = VIEWS.iter().find(|&&v| about(v).0 == title) {
        VIEW.set(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_view_is_in_the_list_once_and_leads_back() {
        let rows = home_rows();
        assert_eq!(rows.len(), VIEWS.len());
        for (row, &v) in rows.iter().zip(&VIEWS) {
            assert!(matches!(row, Row::Hint(r, _) if matches!(&**r, Row::Item(_, _, Cmd::BarView(w)) if *w == v)));
            show(v);
            assert_eq!(trail().len(), 1);
            close_view();
            assert!(is_home() && trail().is_empty());
        }
        show(TopbarView::BarMenu);
        assert_eq!(trail().len(), 2);
        close_view();
        assert_eq!(current_view(), TopbarView::More);
        go_home();
    }
}
