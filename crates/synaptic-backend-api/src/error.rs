use std::fmt;

/// Failure from a package backend.
///
/// Concrete bindings (`rust-apt` error types and similar) stay inside the backend crate.
/// This enum only carries a message the UI can show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendError {
    Failed { message: String },
}

impl BackendError {
    pub fn failed(message: impl Into<String>) -> Self {
        Self::Failed {
            message: message.into(),
        }
    }
}

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failed { message } => f.write_str(message),
        }
    }
}

impl std::error::Error for BackendError {}
