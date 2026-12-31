//! The layout is pure but for the widths of four words, which the tests give themselves.
use super::*;
use super::layout::place_with;

const WORDS: [i32; 4] = [28, 26, 30, 44]; // English at 100 %

struct On;
impl On { fn at(dpi: u32) -> Self { TEST_ON.set(true); set_dpi(dpi); On } }
impl Drop for On { fn drop(&mut self) { set_dpi(96); TEST_ON.set(false); } }

fn at(cw: i32, tabs: usize) -> Layout { place_with(cw, layout_tabs(cw, tabs, 0), WORDS.map(sc)) }

fn shown(r: &RECT) -> bool { r.right > r.left }

fn buttons(l: &Layout) -> Vec<(&'static str, RECT)> {
    let mut v = vec![("back", l.back), ("fwd", l.fwd), ("up", l.up), ("reload", l.reload), ("pill", l.pill), ("search", l.search),
        ("new", l.new), ("share", l.share), ("sort", l.sort), ("view", l.view), ("more", l.more), ("side", l.side), ("plus", l.plus)];
    v.extend(l.cmds.iter().map(|r| ("cmd", *r)));
    v.extend(l.tabs.iter().map(|r| ("tab", *r)));
    v.retain(|(_, r)| shown(r));
    v
}

#[test]
fn nothing_overlaps_or_leaves_the_window_at_any_width() {
    for dpi in [96, 120, 144, 192, 240] {
        let _on = On::at(dpi);
        for cw in (sc(200)..sc(1900)).step_by(7) {
            for tabs in [1, 3, 12] {
                let v = buttons(&at(cw, tabs));
                for (i, (a, r)) in v.iter().enumerate() {
                    assert!(r.left >= 0 && r.right <= cw && r.top >= 0 && r.bottom < height(), "{a} at {cw} px, {dpi} dpi");
                    for (b, o) in &v[i + 1..] {
                        assert!(r.right <= o.left || o.right <= r.left || r.bottom <= o.top || o.bottom <= r.top, "{a} on {b} at {cw} px, {dpi} dpi");
                    }
                }
            }
        }
    }
}

#[test]
fn the_tabs_leave_room_for_the_caption_buttons_and_for_dragging() {
    let _on = On::at(96);
    for cw in [360, 700, 1200] {
        let l = at(cw, 9);
        let end = buttons(&l).iter().filter(|(n, _)| matches!(*n, "tab" | "plus")).map(|(_, r)| r.right).max().unwrap();
        assert!(end <= cw - 3 * 46 - caption::MIN_CAPTION, "{end} of {cw}");
        assert!(caption_at(&l, cw, cw - 20, 15, false), "close belongs to the frame");
        assert!(!caption_at(&l, cw, l.pill.left + 5, l.pill.top + 5, false));
    }
}

#[test]
fn a_usual_window_shows_every_command_and_a_narrow_one_keeps_the_menu() {
    let _on = On::at(96);
    let l = at(1000, 1);
    assert!(l.cmds.len() == 5 && shown(&l.share) && shown(&l.sort) && shown(&l.view) && shown(&l.side) && shown(&l.search));
    assert!(wide(&l.new) && wide(&l.sort) && wide(&l.view) && wide(&l.side));
    // Share stands before Delete, as in Explorer
    assert!(l.cmds[3].right <= l.share.left && l.share.right <= l.cmds[4].left);
    for cw in 200..1000 { assert!(shown(&at(cw, 1).more), "{cw}"); }
}

#[test]
fn a_wider_window_never_shows_less() {
    let _on = On::at(96);
    let count = |cw| { let l = at(cw, 1); buttons(&l).iter().filter(|(n, _)| *n != "tab" && *n != "plus").count() };
    for cw in 201..1400 { assert!(count(cw) >= count(cw - 1), "{cw}"); }
}

#[test]
fn the_rows_keep_their_height() {
    let _on = On::at(96);
    assert_eq!(chrome_height(400), chrome_height(1900));
    assert_eq!(height(), 137);
}

#[test]
fn grey_buttons_ignore_a_click_and_the_rest_never_do() {
    let none = Can::default();
    for k in [NEW, SHARE, CMD, CMD + 1, CMD + 2, CMD + 3, CMD + 4] { assert!(!none.key(k), "{k}"); }
    for k in [BACK, UP, SEARCH, VIEW, SORT, MORE, SIDE, TAB, CLOSE] { assert!(none.key(k), "{k}"); }
    // a file in a read-only place can still be copied and shared
    let take = Can { take: true, ..none };
    assert!(take.key(CMD + 1) && take.key(SHARE) && !take.key(CMD) && !take.key(CMD + 4));
}

#[test]
fn home_and_this_pc_stand_apart_in_the_left_pane() {
    let row = |path: &str| NavItem { title: String::new(), path: path.into(), glyph: "", cap: None, sec: None, depth: 0 };
    assert_eq!(nav_gaps(&row(crate::HOME)), (0, 0), "the other layout has none");
    let _on = On::at(96);
    assert_eq!(nav_gaps(&row(crate::HOME)), (0, NAV_GAP));
    assert_eq!(nav_gaps(&row(crate::THIS_PC)), (NAV_GAP, 0));
    assert_eq!(nav_gaps(&row(r"C:\")), (0, 0));
}
