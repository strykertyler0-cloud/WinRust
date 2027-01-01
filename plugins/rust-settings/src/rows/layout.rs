//! Row heights and where a row sits. As in the Settings of Windows 11 every row is a card of its own with a small gap below;
//! facts, the parts of a picture and what unfolds under a row share one card.

use crate::*;

/// The row itself, without its description.
pub(crate) fn plain(row: &Row) -> &Row {
    match row {
        Row::Hint(inner, _) | Row::Sub(inner) => plain(inner),
        r => r,
    }
}

/// Takes away the titles with nothing under them.
pub(crate) fn drop_empty_sections(rows: &mut Vec<Row>) {
    for i in (0..rows.len()).rev() {
        if matches!(rows[i], Row::Header(_)) && rows.get(i + 1).is_none_or(|r| matches!(r, Row::Header(_))) { rows.remove(i); }
    }
}

/// A command that stands in a list inside one card, not in a card of its own.
fn listed_cmd(cmd: &Cmd) -> bool { matches!(cmd, Cmd::OpenShortcuts(Some(_)) | Cmd::AdapterStatus(..) | Cmd::Portal) }

/// The height (logical px) of a row, without the gap under it.
pub(crate) fn row_height(row: &Row) -> i32 {
    match row {
        Row::Header(_) => HEAD_ROW,
        Row::Hero(..) => HERO_H,
        Row::Title(..) => TITLE_H,
        Row::Aside => if WIDE.get() { 0 } else { 6 },
        Row::Sub(inner) => row_height(inner),
        Row::Detail(_) => DETAIL_H,
        Row::Info(..) | Row::State(..) => INFO_H,
        Row::Wifi(..) => WIFI_H,
        Row::Item(_, _, cmd) if listed_cmd(cmd) => ROW_H,
        Row::Arrange(_) | Row::Styles(_) | Row::Walls(..) | Row::Swatches(_) | Row::Preview(_) | Row::BarPreview(..) | Row::BarPosition(_)
            | Row::BarMenuItem(..) | Row::CtxMenuItem(..) => ROW_H,
        _ => CARD_H,
    }
}

/// `row` continues the card of `above`.
pub(crate) fn joined(above: &Row, row: &Row) -> bool {
    if matches!(row, Row::Sub(_)) { return true; }
    let (a, b) = (plain(above), plain(row));
    let fact = |r: &Row| matches!(r, Row::Info(..) | Row::State(..));
    match (a, b) {
        (Row::Header(_) | Row::Hero(..) | Row::Aside, _) | (_, Row::Header(_) | Row::Hero(..) | Row::Aside) => false,
        (Row::Adapter(_, open), _) => *open && (fact(b) || matches!(b, Row::Item(_, _, Cmd::AdapterStatus(..)))),
        (_, Row::Item(_, _, Cmd::AdapterStatus(..))) => fact(a),
        (Row::Wifi(..) | Row::Item(_, _, Cmd::Portal), Row::Wifi(..) | Row::Item(_, _, Cmd::Portal)) => true,
        (Row::Item(_, _, Cmd::OpenShortcuts(Some(_))), Row::Item(_, _, Cmd::OpenShortcuts(Some(_)))) => true,
        (Row::Menu(_) | Row::Detail(_), Row::Detail(_)) => true,
        (Row::Cycle(_, _, Op::Gallery) | Row::Styles(_), Row::Styles(_)) | (Row::Walls(..), Row::Walls(..)) => true,
        (_, Row::Arrange(1..) | Row::Preview(1..) | Row::Swatches(1..) | Row::BarPreview(_, 1..) | Row::BarPosition(1..)) => true,
        (Row::BarMenuItem(..), Row::BarMenuItem(..)) | (Row::CtxMenuItem(..), Row::CtxMenuItem(..)) => true,
        _ => fact(a) && fact(b),
    }
}

/// The space above row `i`, between its card and the one before.
fn gap(rows: &[Row], i: usize) -> i32 {
    let apart = i > 0 && !matches!(rows[i], Row::Header(_)) && !matches!(rows[i - 1], Row::Header(_)) && !joined(&rows[i - 1], &rows[i]);
    if apart { GAP } else { 0 }
}

thread_local! {
    /// The window has room for the two columns of Home.
    static WIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Tells the layout how wide (logical px) the column of the rows is.
pub(crate) fn set_width(w: i32) { WIDE.set(w >= 640); }

/// Where the second column starts: the row after `Row::Aside`, when there is one and room for it.
pub(crate) fn second_column(rows: &[Row]) -> Option<usize> {
    if !WIDE.get() { return None; }
    rows.iter().position(|r| matches!(r, Row::Aside)).map(|i| i + 1)
}

/// Left and right end of row `i` in the column from `l` to `r`; `gap`: between the two columns.
pub(crate) fn row_x(rows: &[Row], i: usize, l: i32, r: i32, gap: i32) -> (i32, i32) {
    match second_column(rows) {
        None => (l, r),
        Some(_) if matches!(rows[i], Row::Hero(..)) => (l, r),
        Some(second) if i < second => (l, (l + r - gap) / 2),
        Some(_) => ((l + r + gap) / 2, r),
    }
}

/// The top (logical px, from the top of the rows) of each row; the last value is the total height.
pub(crate) fn row_tops(rows: &[Row]) -> Vec<i32> {
    let mut tops = Vec::with_capacity(rows.len() + 1);
    let second = second_column(rows);
    let (mut y, mut first_bottom) = (0, 0);
    for (i, r) in rows.iter().enumerate() {
        if second == Some(i) {
            first_bottom = y;
            y = rows.iter().take_while(|r| matches!(r, Row::Hero(..))).map(row_height).sum::<i32>();
        }
        y += gap(rows, i);
        tops.push(y);
        y += row_height(r);
    }
    tops.push(y.max(first_bottom));
    tops
}

/// The top (logical px) of row `i`; the total height when `i` is past the last row.
pub(crate) fn row_top(rows: &[Row], i: usize) -> i32 {
    if second_column(rows).is_some() { return row_tops(rows)[i.min(rows.len())]; }
    let n = i.min(rows.len());
    let above: i32 = (0..n).map(|k| gap(rows, k) + row_height(&rows[k])).sum();
    above + if i < rows.len() { gap(rows, i) } else { 0 }
}

/// The row under `y` (device px), scrolled by `scroll` (device px), when the rows start at `top` (device px). None between two.
pub(crate) fn row_at(rows: &[Row], y: i32, top: i32, scroll: i32, p: &dyn Fn(i32) -> i32) -> Option<usize> {
    if y < top {
        return None;
    }
    let y = y + scroll - top;
    let tops = row_tops(rows);
    let i = tops[..rows.len()].partition_point(|&t| p(t) <= y).checked_sub(1)?;
    (y < p(tops[i] + row_height(&rows[i]))).then_some(i)
}

/// The row under a point: `row_at` for the column the point is in. `x` and the ends of the column in device px.
pub(crate) fn row_at_point(rows: &[Row], (x, y): (i32, i32), (l, r): (i32, i32), top: i32, scroll: i32, p: &dyn Fn(i32) -> i32) -> Option<usize> {
    let Some(second) = second_column(rows) else { return row_at(rows, y, top, scroll, p) };
    let (tops, y) = (row_tops(rows), y + scroll - top);
    (0..rows.len()).filter(|&i| i + 1 != second).find(|&i| {
        let (l, r) = row_x(rows, i, l, r, p(COLUMN_GAP));
        x >= l && x < r && y >= p(tops[i]) && y < p(tops[i] + row_height(&rows[i]))
    })
}

/// The most the rows of a page can be scrolled (logical px) in a client area `ch` px high (logical px).
pub(crate) fn max_scroll(rows: &[Row], ch: i32) -> i32 {
    (ROWS_TOP + row_top(rows, rows.len()) + 24 - ch).max(0)
}

/// The scroll (logical px) that shows the expanded right-click menu entry and its detail lines in a page `ch` high.
pub(crate) fn reveal_open_menu(rows: &[Row], scroll: i32, ch: i32) -> i32 {
    let Some(start) = rows.iter().position(|r| matches!(r, Row::Menu(e) if menu::is_open(&e.clsid))) else { return scroll };
    let mut end = start + 1;
    while matches!(rows.get(end), Some(Row::Detail(_))) {
        end += 1;
    }
    let (top, bottom) = (row_top(rows, start), row_tops(rows)[end - 1] + row_height(&rows[end - 1]));
    let view = (ch - ROWS_TOP).max(0);
    let mut s = scroll;
    if bottom + 12 > s + view {
        s = bottom + 12 - view; // bring the bottom of the details into view when they run past it
    }
    if top < s {
        s = top; // longer than the view: show the entry from its top
    }
    s.clamp(0, max_scroll(rows, ch))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<Row> {
        let d = |s: &str| Row::Detail(menu::Detail::Info(s.into(), String::new()));
        vec![Row::Header("H".into()), entry(0), d("a"), d("b"), Row::Info("x".into(), String::new()), Row::Info("y".into(), String::new())]
    }

    fn entry(i: usize) -> Row {
        Row::Menu(menu::Entry { name: format!("m{i}"), subtitle: String::new(), clsid: format!("{{{i:08X}-0000-0000-0000-000000000000}}"), on: true, details: vec![] })
    }

    #[test]
    fn rows_stand_apart_and_what_belongs_together_shares_a_card() {
        let rows = rows();
        let menu = HEAD_ROW + CARD_H;
        let facts = menu + 2 * DETAIL_H + GAP;
        assert_eq!(row_tops(&rows), [0, HEAD_ROW, menu, menu + DETAIL_H, facts, facts + INFO_H, facts + 2 * INFO_H]);
        for i in 0..=rows.len() {
            assert_eq!(row_top(&rows, i), row_tops(&rows)[i], "row {i}");
        }
        let p = |v: i32| v;
        assert_eq!(row_at(&rows, HEAD_ROW - 1, 0, 0, &p), Some(0));
        assert_eq!(row_at(&rows, HEAD_ROW, 0, 0, &p), Some(1));
        assert_eq!(row_at(&rows, facts - 1, 0, 0, &p), None, "between two cards");
        assert_eq!(row_at(&rows, facts, 0, 0, &p), Some(4));
        assert_eq!(row_at(&rows, facts + 2 * INFO_H, 0, 0, &p), None);
        assert_eq!(row_at(&rows, 0, ROW_H, 0, &p), None);
        assert_eq!(row_at(&[], 5, 0, 0, &p), None);
    }

    #[test]
    fn the_end_of_the_page_is_reached() {
        let rows = rows();
        assert_eq!(max_scroll(&rows, 620), 0);
        assert_eq!(max_scroll(&rows, 100), ROWS_TOP + row_top(&rows, rows.len()) + 24 - 100);
    }

    #[test]
    fn a_picture_is_one_card() {
        let rows = [Row::Preview(0), Row::Preview(1), Row::Preview(2), Row::Preview(3), Row::Swatches(0), Row::Swatches(1)];
        assert_eq!(row_top(&rows, 4), 4 * ROW_H + GAP);
        assert_eq!(row_top(&rows, 6), 6 * ROW_H + GAP);
    }

    #[test]
    fn opening_an_entry_scrolls_its_details_into_view() {
        let mut rows: Vec<Row> = (0..30).map(entry).collect();
        let clsid = match &rows[20] { Row::Menu(e) => e.clsid.clone(), _ => unreachable!() };
        rows.insert(21, Row::Detail(menu::Detail::Info("x".into(), String::new())));
        rows.insert(22, Row::Detail(menu::Detail::Info("y".into(), String::new())));
        menu::toggle_open(&clsid);
        let (top, end, view) = (row_top(&rows, 20), row_tops(&rows)[22] + DETAIL_H, 620 - ROWS_TOP);
        assert_eq!(reveal_open_menu(&rows, 0, 620), end + 12 - view);
        assert_eq!(reveal_open_menu(&rows, top - 10, 620), top - 10, "already fully in view");
        assert_eq!(reveal_open_menu(&rows, top + 90, 620), top, "the entry itself came closer, its top comes back");
        menu::toggle_open(&clsid);
    }
}
