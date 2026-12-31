//! The sort order of a folder window: a submenu of the folder's menu, and the menu of the Windows 11 Sort button.
use super::*;
use crate::menu;

const FOLDERS_FIRST: i32 = 14;
const EVERYWHERE: i32 = 65;
const BY_DATE: i32 = 13;
const BY_TYPE: i32 = 58;

/// The columns, the direction and what goes with them. The ids are those of the folder's menu, which holds this one.
pub(super) unsafe fn populate(sort: HMENU) {
    let (col, asc) = (SORT_COL.load(Relaxed), SORT_ASC.load(Relaxed));
    // columns of sort_rows: 0 name, 1 modified, 2 type, 3 size, 4 availability, 5 created, 6 duration
    let cols = [
        (0usize, "\u{E8D2}", tr!("rust_explorer.name")),
        (1, "\u{E787}", tr!("rust_explorer.date_modified")),
        (2, "\u{E7C3}", tr!("rust_explorer.type")),
        (3, "\u{E9D9}", tr!("rust_explorer.size")),
        (4, "\u{E753}", crate::availability::label()),
        (sort_extra::CREATED_COL, "\u{E787}", sort_extra::created_label()),
        (sort_extra::DURATION_COL, "\u{E823}", sort_extra::duration_label()),
    ];
    unsafe {
        for (c, glyph, lbl) in cols { menu::item(sort, 20 + c, glyph, lbl, col == c); }
        menu::sep(sort);
        menu::item(sort, 30, "\u{E74A}", tr!("rust_explorer.ascending"), asc);
        menu::item(sort, 31, "\u{E74B}", tr!("rust_explorer.descending"), !asc);
        menu::sep(sort);
        menu::item(sort, FOLDERS_FIRST as usize, "\u{E8B7}", tr!("rust_explorer.folders_first"), !mixed_marker().exists());
        if !ui::searching() && !this_pc(&cur_dir()) {
            menu::item(sort, EVERYWHERE as usize, "\u{E8B3}", tr!("rust_explorer.use_this_order_in_all_folders"), false);
        }
    }
}

pub(super) unsafe fn append_groups(m: HMENU) {
    unsafe {
        menu::item(m, BY_DATE as usize, "\u{E81C}", tr!("rust_explorer.group_by_date"), group_by(&cur_dir()) == Some(Group::Date));
        menu::item(m, BY_TYPE as usize, "\u{E7C3}", tr!("rust_explorer.group_by_type"), group_by(&cur_dir()) == Some(Group::Type));
    }
}

pub(super) fn owns(id: i32) -> bool { matches!(id, 20..=26 | 30 | 31 | FOLDERS_FIRST | EVERYWHERE | BY_DATE | BY_TYPE) }

pub(super) fn pick(h: HWND, id: i32) {
    let dir = cur_dir();
    match id {
        20..=26 | 30 | 31 if ui::searching() => { // the hits in place: a reload would close the search
            let (col, asc) = if id < 30 { (id as usize - 20, SORT_ASC.load(Relaxed)) } else { (SORT_COL.load(Relaxed), id == 30) };
            return sort_column(h, ST.with_borrow(|st| st.list), col, asc);
        }
        20..=26 => { SORT_COL.store(id as usize - 20, Relaxed); folders::remember_sort(h, &dir); } // the reload below sorts again
        30 | 31 => { SORT_ASC.store(id == 30, Relaxed); folders::remember_sort(h, &dir); }
        EVERYWHERE => folders::sort_everywhere(h),
        BY_DATE => flip_group(&dir, Group::Date),
        BY_TYPE => flip_group(&dir, Group::Type),
        FOLDERS_FIRST => flip_marker(&mixed_marker()),
        _ => return,
    }
    reload_kept(h);
    if id == 23 { calc_dir_folder_sizes(h, true, None); }
}

/// The Sort button of the command bar: its menu under it.
pub(crate) fn drop_down(h: HWND) {
    if this_pc(&cur_dir()) && !ui::searching() { return; } // volumes stay in drive-letter order
    let id = unsafe {
        let m = CreatePopupMenu();
        populate(m);
        menu::sep(m);
        append_groups(m);
        menu::track_at(h, m, ui::win11::anchor(|l| l.sort))
    };
    pick(h, id);
}
