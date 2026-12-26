//! Purpose: structural smoke check of `AptBackend::list_packages` against the host APT cache.
//! Oracle: the Ubuntu/Debian system cache is expected to contain the `apt` package.
//! This is not a full `apt-cache` diff. Exact versions and the full package set are not pinned.
//! Fixture: the host APT cache. The test is ignored so `cargo test --workspace` stays hermetic.
//! Edge cases: empty names or versions, unsorted output, missing `apt` package.
//! Limitations: does not modify the system, does not compare every row with `apt-cache`,
//! and fails on a machine whose cache does not contain `apt`.

use synaptic_backend_api::PackageBackend;
use synaptic_backend_apt::AptBackend;

#[test]
#[ignore = "reads the host APT cache; run on Ubuntu/WSL"]
fn system_cache_lists_named_versions() {
    let backend = AptBackend::open().expect("start apt backend");
    let rows = backend.list_packages().expect("list packages");
    assert!(!rows.is_empty(), "system cache returned no packages");
    for row in &rows {
        assert!(!row.name.is_empty(), "package name must be non-empty");
        assert!(!row.version.is_empty(), "package version must be non-empty");
    }
    let mut sorted = rows.clone();
    sorted.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
    assert_eq!(rows, sorted, "rows must be sorted by name, then version");
    assert!(
        rows.iter().any(|row| row.name == "apt"),
        "system cache did not contain the apt package"
    );
}
