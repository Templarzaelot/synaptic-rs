//! Stable package-backend boundary.
//!
//! Higher layers depend on this crate. Concrete backends (APT today) depend on it.
//! They are not dependencies of this crate.

mod contract;
mod error;

pub use contract::{assert_lists_expected, assert_rows_well_formed, sort_packages};
pub use error::BackendError;
pub use synaptic_core::PackageSummary;

/// OS package-manager operations used by the application.
///
/// M0 defines listing only. Later milestones extend this trait.
/// Implementors must be safe to share across Tauri threads (`Send + Sync`).
/// Backends that wrap a non-thread-safe library confine that library to one thread.
pub trait PackageBackend: Send + Sync {
    /// Real packages that have a candidate or installed version.
    ///
    /// Each row has a non-empty name and version. Rows are sorted by name, then version,
    /// using lexicographic string order. Virtual packages with no version are omitted.
    fn list_packages(&self) -> Result<Vec<PackageSummary>, BackendError>;
}
