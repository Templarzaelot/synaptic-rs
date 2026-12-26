//! Domain types shared by every package backend.
//!
//! M0 carries only the list-row DTO. Status, dependencies, and staging live in later milestones.

use serde::{Deserialize, Serialize};

/// One row in the package list.
///
/// `version` is the APT candidate version when one exists, otherwise the installed version.
/// Comparison and sort order are lexicographic on the raw strings, not Debian version order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageSummary {
    pub name: String,
    pub version: String,
}
