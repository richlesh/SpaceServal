//! UI-free SpaceServal logic, usable from the GUI and from tests.
//!
//! - [`cache`]: persistent checksum cache (SQLite).
//! - [`duplicates`]: duplicate-file finder.

pub mod cache;
pub mod duplicates;
