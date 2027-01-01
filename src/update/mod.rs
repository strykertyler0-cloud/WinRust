//! Replacing installed programs with the ones this setup carries. Nothing here goes online: a new version arrives as a new
//! setup exe, built locally.
//!
//! A running exe cannot be overwritten but can be renamed: the old one becomes `<name>.exe.old` (deleted on the next run)
//! and the new one is used from the program's next start.
use crate::*;
mod keep;
mod parts;
mod swap;

pub(crate) use keep::keep_own_copy;
pub(crate) use parts::StaleCheck;
pub(crate) use swap::target_files;

/// This build's version.
pub(crate) fn current() -> &'static str {
    concat!("v", env!("CARGO_PKG_VERSION"))
}
