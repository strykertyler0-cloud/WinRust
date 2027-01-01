//! Bar settings: what is installed and where the project lives (#2484).

use super::*;
use winrust_common::install;

pub(super) const SECTION: usize = 11;
pub(super) fn rows() -> Vec<Row> {
    let project = install::PROJECT;
    let version = install::installed_version().unwrap_or_else(|| "-".into());
    let copied = tr!("topbar.copied");
    vec![
        head("WinRust"),
        Row::new(tr!("topbar.installed_version"), Kind::Action, {
            let version = version.clone();
            move |_| if unsafe { super::hist::set_text(WIN.get(), &version) } { COPIED.set(Some(0)) }
        }).hint(if COPIED.get() == Some(0) { copied } else { &version }),
        Row::new(tr!("topbar.copy_icon_licenses"), Kind::Action, |_| {
            if unsafe { super::hist::set_text(WIN.get(), include_str!("../status/system-icons-NOTICES.txt")) } { COPIED.set(Some(1)) }
        }).hint(if COPIED.get() == Some(1) { copied } else { "" }),
        Row::new(tr!("topbar.the_project_on_github"), Kind::Action, move |_| unsafe { crate::open(&wide(project)) }).hint(project.trim_start_matches("https://")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_section_is_the_last_one() {
        assert_eq!(sections().len(), SECTION + 1);
        assert_eq!(rows().iter().filter(|r| r.live()).count(), 3);
    }
}
