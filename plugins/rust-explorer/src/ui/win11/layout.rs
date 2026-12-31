//! Where everything stands in the three rows above the list. The rows keep their height at every width, so the list never
//! jumps while the window is resized: a narrow window loses words first, then buttons, which the "…" menu takes over.
use super::*;

const ROW: i32 = 48; // the address row and the command bar
const BTN: i32 = 36;
const PAD: i32 = 8;
const GAP: i32 = 4;
const ICON: i32 = 40; // a command button without a word
const SEP: i32 = 13; // a line between two groups with the space around it
pub(crate) const WORD: i32 = 52; // a button wider than this shows its word

/// Height of the tabs, the address row, the command bar and the line under them.
pub(crate) fn height() -> i32 { sc(STRIP_H + 2 * ROW) + 1 }

/// A button with its word shows it when it is this wide.
pub(crate) fn wide(r: &RECT) -> bool { r.right - r.left > sc(WORD) }

/// Widths of the words on New, Sort, View and Details, in pixels.
type Words = [i32; 4];

thread_local! { static WORDS: Cell<Option<Words>> = const { Cell::new(None) }; }

/// The font, the language or the scale changed.
pub(crate) fn forget_widths() { WORDS.set(None); }

fn words() -> Words {
    if let Some(w) = WORDS.get() { return w; }
    let all = unsafe {
        let dc = GetDC(ptr::null_mut());
        let old = SelectObject(dc, kept_font(13, 400, ui_face()) as HGDIOBJ);
        let all = [crate::new_label(), sort_label(), viewmode::title(), side_label()].map(|s| label_width(dc, s));
        SelectObject(dc, old);
        ReleaseDC(ptr::null_mut(), dc);
        all
    };
    WORDS.set(Some(all));
    all
}

/// What the command bar shows at one width.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Show { new: bool, menus: bool, side: bool, cmds: usize, sort: bool, view: bool }

/// From everything to next to nothing: words go first, then the buttons, all of which are in the "…" menu too.
const STEPS: [Show; 9] = [
    Show { new: true, menus: true, side: true, cmds: 5, sort: true, view: true },
    Show { new: true, menus: true, side: false, cmds: 5, sort: true, view: true },
    Show { new: true, menus: false, side: false, cmds: 5, sort: true, view: true },
    Show { new: false, menus: false, side: false, cmds: 5, sort: true, view: true },
    Show { new: false, menus: false, side: false, cmds: 5, sort: false, view: false },
    Show { new: false, menus: false, side: false, cmds: 4, sort: false, view: false },
    Show { new: false, menus: false, side: false, cmds: 2, sort: false, view: false },
    Show { new: false, menus: false, side: false, cmds: 1, sort: false, view: false },
    Show { new: false, menus: false, side: false, cmds: 0, sort: false, view: false },
];

/// A button with a word: icon, word, and the chevron of its menu.
fn word_w(word: i32, chevron: bool) -> i32 { (word + sc(if chevron { 60 } else { 46 })).max(sc(WORD + 2)) }

fn menu_w(on: bool, word: i32) -> i32 { if on { word_w(word, true) } else { sc(ICON) } }

impl Show {
    fn buttons(self) -> i32 { self.cmds as i32 + i32::from(self.cmds == 5) } // Share stands before Delete
    fn width(self, [new, sort, view, side]: Words) -> i32 {
        let gap = sc(GAP);
        let mut w = sc(PAD) * 2 + menu_w(self.new, new) + sc(SEP) + self.buttons() * (sc(ICON) + gap);
        if self.sort { w += sc(SEP) + menu_w(self.menus, sort) + gap; }
        if self.view { w += menu_w(self.menus, view) + gap; }
        w + sc(SEP) + sc(ICON) + gap + if self.side { word_w(side, false) } else { sc(ICON) }
    }
}

/// The three rows for a client area `cw` wide.
pub(crate) fn place(cw: i32, strip: TabStrip) -> Layout { place_with(cw, strip, words()) }

pub(super) fn place_with(cw: i32, strip: TabStrip, words: Words) -> Layout {
    let TabStrip { tabs, close, prev: tabs_prev, next: tabs_next, plus, first: tab_first, visible: tab_visible } = strip;
    let hidden = rc(0, 0, 0, 0);
    // the address row
    let (t, b) = (sc(STRIP_H + PAD), sc(STRIP_H + ROW - PAD));
    let search_w = (cw / 4).clamp(sc(150), sc(340));
    let room = cw - 2 * sc(PAD);
    let step = sc(BTN + GAP);
    // Back and Up stay longest; the address keeps 120 px as long as it can
    let nav = [4, 3, 2, 1].into_iter().find(|n| room - n * step - sc(120 + GAP) >= search_w).unwrap_or(if room > step * 2 { 1 } else { 0 });
    let search = if room - nav * step - sc(60) >= search_w { rc(cw - sc(PAD) - search_w, t, cw - sc(PAD), b) } else { hidden };
    let mut x = sc(PAD);
    let mut next = |shown: bool| {
        if !shown { return hidden; }
        let r = rc(x, t, x + sc(BTN), b);
        x += step;
        r
    };
    let (back, fwd, up, reload) = (next(nav >= 1), next(nav >= 3), next(nav >= 2), next(nav >= 4));
    let right = if search.right > 0 { search.left - sc(PAD) } else { cw - sc(PAD) };
    let left = (x + sc(GAP)).min(right.max(0));
    let pill = rc(left, t, right.max(left), b);

    // the command bar
    let (t, b) = (sc(STRIP_H + ROW + 6), sc(STRIP_H + 2 * ROW - 6));
    let show = STEPS.into_iter().find(|s| s.width(words) <= cw);
    let (mut x, mut seps, mut cmds) = (sc(PAD), vec![], vec![]);
    let Some(show) = show else {
        // no room for a bar at all: the menu that has everything
        let more = rc((cw - sc(ICON)).max(0) / 2, t, ((cw + sc(ICON)) / 2).min(cw).max(0), b);
        return Layout { tabs, close, tabs_prev, tabs_next, tab_first, tab_visible, plus, back, fwd, up, reload, new: hidden, pill, search, view: hidden, side: hidden, more, cmds, share: hidden, sort: hidden, seps };
    };
    let mut put = |w: i32| {
        let r = rc(x, t, x + w, b);
        x += w + sc(GAP);
        r
    };
    let new = put(menu_w(show.new, words[0]));
    let sep = |r: RECT, seps: &mut Vec<i32>| seps.push(r.right + (sc(GAP) + sc(SEP)) / 2);
    let mut last = new;
    let skip = sc(SEP) - sc(GAP);
    let mut share = hidden;
    if show.cmds > 0 {
        sep(last, &mut seps);
        put(skip);
        for i in 0..show.cmds {
            if i == 4 { share = put(sc(ICON)); }
            cmds.push(put(sc(ICON)));
        }
        last = cmds[show.cmds - 1];
    }
    let (mut sort, mut view) = (hidden, hidden);
    if show.sort {
        sep(last, &mut seps);
        put(skip);
        sort = put(menu_w(show.menus, words[1]));
        view = put(menu_w(show.menus, words[2]));
        last = view;
    }
    sep(last, &mut seps);
    put(skip);
    let more = put(sc(ICON));
    let side_w = if show.side { word_w(words[3], false) } else { sc(ICON) };
    let side = rc(cw - sc(PAD) - side_w, t, cw - sc(PAD), b);
    Layout { tabs, close, tabs_prev, tabs_next, tab_first, tab_visible, plus, back, fwd, up, reload, new, pill, search, view, side, more, cmds, share, sort, seps }
}

/// The right end of the search box: its magnifier, or the cross that closes the results.
pub(crate) fn clear_rect(l: &Layout) -> RECT { rc((l.search.right - sc(34)).max(l.search.left), l.search.top, l.search.right, l.search.bottom) }
