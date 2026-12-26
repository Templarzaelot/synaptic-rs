//! Shared `list_packages` checks.
//!
//! Later backends call these helpers with their own fixture. The helpers do not open an APT cache.

use crate::{BackendError, PackageBackend, PackageSummary};

/// Lexicographic order by name, then version string.
pub fn sort_packages(rows: &mut [PackageSummary]) {
    rows.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
}

/// Names and versions are non-empty, and the slice is already sorted.
pub fn assert_rows_well_formed(rows: &[PackageSummary]) {
    for row in rows {
        assert!(!row.name.is_empty(), "package name must be non-empty");
        assert!(!row.version.is_empty(), "package version must be non-empty");
    }
    let mut sorted = rows.to_vec();
    sort_packages(&mut sorted);
    assert_eq!(
        rows, &sorted,
        "list_packages must return rows sorted by name, then version"
    );
}

/// `list_packages` matches `expected` after the contract sort, and the rows are well formed.
pub fn assert_lists_expected(
    backend: &dyn PackageBackend,
    expected: &[PackageSummary],
) -> Result<(), BackendError> {
    let mut expected = expected.to_vec();
    sort_packages(&mut expected);
    let rows = backend.list_packages()?;
    assert_eq!(rows, expected);
    assert_rows_well_formed(&rows);
    Ok(())
}
