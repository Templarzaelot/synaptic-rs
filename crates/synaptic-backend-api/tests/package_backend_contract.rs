//! Purpose: protect `PackageBackend::list_packages` (non-empty fields, sort, exact versions).
//! Oracle: none. The invariant is checked against a fixture backend in this file.
//! Fixture: in-memory package rows. No host APT cache.
//! Edge cases: empty cache; unsorted input; a Debian epoch version (`1:2.3-4ubuntu1`);
//! empty name; empty version.
//! Limitations: details, dependencies, broken packages, change plans, repositories, and
//! `apt-cache` comparison are later milestones. This suite does not import a concrete backend.

use synaptic_backend_api::{
    BackendError, PackageBackend, PackageSummary, assert_lists_expected, assert_rows_well_formed,
    sort_packages,
};

struct FixtureBackend {
    rows: Vec<PackageSummary>,
}

impl PackageBackend for FixtureBackend {
    fn list_packages(&self) -> Result<Vec<PackageSummary>, BackendError> {
        let mut rows = self.rows.clone();
        sort_packages(&mut rows);
        Ok(rows)
    }
}

fn summary(name: &str, version: &str) -> PackageSummary {
    PackageSummary {
        name: name.to_string(),
        version: version.to_string(),
    }
}

#[test]
fn empty_cache_returns_no_rows() {
    let backend = FixtureBackend { rows: Vec::new() };
    assert_lists_expected(&backend, &[]).expect("empty list");
}

#[test]
fn unsorted_rows_come_back_sorted_with_versions_preserved() {
    let backend = FixtureBackend {
        rows: vec![
            summary("zlib1g", "1:1.2.13-1"),
            summary("apt", "2.8.3"),
            summary("apt", "1:2.3-4ubuntu1"),
        ],
    };
    let expected = [
        summary("apt", "1:2.3-4ubuntu1"),
        summary("apt", "2.8.3"),
        summary("zlib1g", "1:1.2.13-1"),
    ];
    assert_lists_expected(&backend, &expected).expect("sorted list");
}

#[test]
#[should_panic(expected = "package name must be non-empty")]
fn rejects_empty_name() {
    assert_rows_well_formed(&[summary("", "1.0")]);
}

#[test]
#[should_panic(expected = "package version must be non-empty")]
fn rejects_empty_version() {
    assert_rows_well_formed(&[summary("apt", "")]);
}
