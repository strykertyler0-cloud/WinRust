//! rust-settings: the rows of every page.
//! (split out of main.rs; shares its items through `super::*`).

use super::*;


mod app_meta;
mod bt_picker;
mod category;
mod devices;
pub(super) mod layout;
mod more;
mod names;
pub(super) mod pages;
mod system;

pub(super) use layout::{row_at_point, row_x, second_column, set_width, drop_empty_sections, joined, max_scroll, plain, reveal_open_menu, row_height, row_top, row_tops};
pub(super) use names::{about, title_of};

pub(super) use devices::{
    adapter_rows, bars, bt_rows, display_rows, hinted, hotspot_rows, power_rows, proxy_rows, sound_rows, storage_rows, toggle_row, vpn_rows, wifi_offline, wifi_rows,
};
pub(super) use pages::{page_rows, page_visible, pages, pages_for, topbar_installed};
#[cfg(test)]
pub(super) use system::{apps_rows, fallback_unmatched_auto_query};
pub(super) use system::{dynamic, filter_apps, menu_rows, normalize_app_query, shortcuts_rows, wu_rows};

#[cfg(test)]
mod tests {
    use super::*;
    use super::devices::display_rows_for;
    use super::pages::{core_records, cpu_text, topbar_installed};

    #[test]
    fn cpu_text_shows_the_counts_that_are_known() {
        assert_eq!(cpu_text("Intel Core i7", 8, 16), "Intel Core i7 (ядер: 8, логических процессоров: 16)");
        assert_eq!(cpu_text("Intel Core i7", 8, 0), "Intel Core i7 (ядер: 8)");
        assert_eq!(cpu_text("Intel Core i7", 0, 16), "Intel Core i7 (логических процессоров: 16)");
        assert_eq!(cpu_text("Intel Core i7", 0, 0), "Intel Core i7");
        assert_eq!(cpu_text("", 0, 0), "?");
    }

    #[test]
    fn core_records_count_only_processor_cores() {
        assert_eq!(core_records(&[RelationProcessorCore, RelationProcessorCore, 2, RelationProcessorCore]), 3);
        assert_eq!(core_records(&[]), 0);
    }

    #[test]
    fn display_rows_arrange_only_several_displays() {
        let arranged = |rows: &[Row]| rows.iter().filter(|r| matches!(r, Row::Arrange(_))).count();
        for n in [0, 1] {
            let rows = display_rows_for(n, Some(true), true);
            assert_eq!(arranged(&rows), 0);
            assert!(!rows.iter().any(|r| matches!(r, Row::Switch(_, _, Op::BarHere))));
        }
        for n in [2, 3] {
            let rows = display_rows_for(n, Some(true), true);
            assert_eq!(arranged(&rows), 4);
            assert!(matches!(&rows[..4], [Row::Arrange(0), Row::Arrange(1), Row::Arrange(2), Row::Arrange(3)]));
            assert_eq!(rows.len(), display_rows_for(1, Some(true), true).len() + 4 + 3 + usize::from(topbar_installed()));
        }
    }

    #[test]
    fn what_a_display_cannot_do_is_not_listed() {
        let has = |rows: &[Row], adaptive: bool| rows.iter().any(|r| match layout::plain(r) {
            Row::Switch(_, _, Op::AdaptiveBrightness) => adaptive,
            Row::Switch(_, _, Op::Hdr) => !adaptive,
            _ => false,
        });
        let (all, none) = (display_rows_for(1, Some(true), true), display_rows_for(1, Some(false), false));
        assert!(has(&all, true) && has(&all, false) && !has(&none, true) && !has(&none, false));
        assert!(!has(&display_rows_for(1, None, true), true), "nothing before the sensor was looked for");
    }

}
