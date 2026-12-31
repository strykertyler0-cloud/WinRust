//! The Windows 11 look family: which styles belong to it, and when it is what a fresh install shows.
use super::{ALL, CUR, READ_AT, Relaxed, Style, now_ms, windows_looks::windows_is_light};

impl Style {
    /// The Windows 11 styles: they also take over its layout (title bar tabs, command bar, taskbar buttons), not just its colours.
    pub fn is_win11(self) -> bool {
        matches!(self, Style::Win11Light | Style::Win11Dark)
    }
}

fn fresh(win11: bool, light: impl FnOnce() -> bool) -> Style {
    if !win11 { return Style::Normal; }
    if light() { Style::Win11Light } else { Style::Win11Dark }
}

/// The style while the user has not picked one: on Windows 11 its own look in Windows' app mode, WinRust's before that.
pub fn default_style() -> Style {
    fresh(crate::win11(), windows_is_light)
}

/// A picked style by its name, else the default one.
pub(super) fn picked_or_default(name: Option<String>) -> Style {
    name.map_or_else(default_style, |n| Style::parse(&n))
}

/// Windows switched between light and dark: whether the default look went with it (never when the user picked a style).
pub(super) fn refresh_default() -> bool {
    let shown = CUR.load(Relaxed);
    let Some(&before) = ALL.get(shown as usize) else { return false };
    if !before.is_win11() || std::env::var_os("WINRUST_STYLE").is_some() || super::read_file("style.txt").is_some() { return false; }
    let now = default_style();
    if now == before { return false; }
    CUR.store(ALL.iter().position(|&v| v == now).unwrap_or(0) as u8, Relaxed);
    READ_AT.store(now_ms().max(1), Relaxed);
    true
}

/// The taskbar's settings that are on in this family until someone chooses, by file: there is no Search, Task View,
/// input-language, gear or power button on the bar, Start comes before Search once that is shown, and there is neither a
/// line before the tray nor a battery percentage.
pub const BAR_ON: [&str; 8] = ["topbar-no-search.txt", "topbar-no-taskview.txt", "topbar-no-lang.txt", "topbar-no-gear.txt",
    "topbar-no-power.txt", "topbar-start-first.txt", "topbar-no-tray-line.txt", "topbar-no-battery-pct.txt"];

/// What a missing settings file of the taskbar means in the current style. For a file of `BAR_ON` "0" is a choice as well
/// and must be written, not removed.
pub fn bar_default(file: &str) -> u32 { u32::from(super::style().is_win11() && BAR_ON.contains(&file)) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_install_follows_windows_11_and_keeps_the_own_look_before_it() {
        assert_eq!(fresh(true, || true), Style::Win11Light);
        assert_eq!(fresh(true, || false), Style::Win11Dark);
        assert_eq!(fresh(false, || unreachable!()), Style::Normal);
    }

    #[test]
    fn a_picked_style_goes_first_and_junk_stays_normal() {
        assert_eq!(picked_or_default(Some("ruby".into())), Style::Ruby);
        assert_eq!(picked_or_default(Some("normal\r\n".into())), Style::Normal);
        assert_eq!(picked_or_default(Some(String::new())), Style::Normal);
        assert_eq!(picked_or_default(None), default_style());
    }

    #[test]
    fn only_the_two_windows_11_styles_are_of_the_family() {
        assert_eq!(ALL.iter().filter(|s| s.is_win11()).count(), 2);
    }
}
