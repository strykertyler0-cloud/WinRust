//! Start's foot, as in Windows 11: who is signed in at the left, one power button at the right, and the menu it opens.

use super::*;

/// Height of the foot, a little darker than the rest of Start.
pub(in crate::fly) const FOOT: i32 = 56;
const MENU_W: i32 = 200;
const ROW_H: i32 = 36;
const PAD: i32 = 4;

/// The power button of a Start `w` x `h`.
pub(in crate::fly) fn power_button(w: i32, h: i32) -> RECT {
    r(w - MARGIN - 40, h - 47, w - MARGIN, h - 9)
}

/// The account button; `room`: where what is at the right of it starts.
pub(in crate::fly) fn account_button(h: i32, room: i32) -> RECT {
    r(MARGIN - 4, h - 49, (MARGIN + 260).min(room - 8), h - 7)
}

/// The menu over the power button for `n` choices, never taller than what is above the foot.
pub(in crate::fly) fn power_menu(w: i32, h: i32, n: usize) -> RECT {
    let (bottom, right) = (h - FOOT + 4, w - MARGIN + 8);
    r(right - MENU_W, (bottom - n as i32 * ROW_H - 2 * PAD).max(8), right, bottom)
}

pub(in crate::fly) fn power_row(menu: RECT, i: usize) -> RECT {
    let top = menu.top + sc(PAD) + i as i32 * sc(ROW_H);
    RECT { left: menu.left + sc(PAD), top, right: menu.right - sc(PAD), bottom: top + sc(ROW_H) }
}

/// What takes a click while the menu is open: its rows, and everything else, which closes it.
pub(in crate::fly) fn power_menu_rects(w: i32, h: i32) -> Vec<(RECT, Act)> {
    let order = power_order();
    if !POWER_MENU.get() || asks_power() || order.is_empty() {
        return Vec::new();
    }
    let menu = power_menu(w, h, order.len());
    let mut v = vec![(r(0, 0, w, h), Act::PowerMenuClose)];
    v.extend(order.iter().enumerate().map(|(i, &p)| (power_row(menu, i), Act::Power(p))));
    v.push((power_button(w, h), Act::PowerMenu)); // the button closes it too
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_stands_over_the_button_and_holds_its_rows() {
        let (w, h) = (600, 660);
        for n in 1..=7 {
            let menu = power_menu(w, h, n);
            assert!(menu.top >= 0 && menu.right <= sc(w) && menu.bottom <= power_button(w, h).top + sc(4));
            let (first, last) = (power_row(menu, 0), power_row(menu, n - 1));
            assert!(first.top > menu.top && last.bottom <= menu.bottom && first.left > menu.left && first.right < menu.right);
        }
    }

    #[test]
    fn the_account_never_reaches_the_power_button() {
        for w in [600, 420, 300] {
            let power = power_button(w, 660);
            assert!(account_button(660, w - MARGIN - 40).right < power.left);
        }
    }
}
