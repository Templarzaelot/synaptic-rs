//! Application facade.
//!
//! Holds the active backend. This crate does not depend on a concrete backend.
//! `src-tauri` constructs the backend and passes it in.

use synaptic_backend_api::{BackendError, PackageBackend};
use synaptic_core::PackageSummary;

/// Coordinates package operations for the desktop shell.
pub struct App {
    backend: Box<dyn PackageBackend>,
}

impl App {
    pub fn new(backend: Box<dyn PackageBackend>) -> Self {
        Self { backend }
    }

    pub fn list_packages(&self) -> Result<Vec<PackageSummary>, BackendError> {
        self.backend.list_packages()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        rows: Vec<PackageSummary>,
    }

    impl PackageBackend for Fixture {
        fn list_packages(&self) -> Result<Vec<PackageSummary>, BackendError> {
            Ok(self.rows.clone())
        }
    }

    #[test]
    fn forwards_list_to_the_backend() {
        let app = App::new(Box::new(Fixture {
            rows: vec![PackageSummary {
                name: "apt".to_string(),
                version: "2.8.3".to_string(),
            }],
        }));
        let rows = app.list_packages().expect("list");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "apt");
        assert_eq!(rows[0].version, "2.8.3");
    }
}
