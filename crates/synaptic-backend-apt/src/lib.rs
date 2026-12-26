//! APT backend.
//!
//! `rust-apt` / `libapt-pkg` is not safe to call from arbitrary threads.
//! This crate keeps the cache on one dedicated thread and exposes a `Send + Sync` backend.

use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use rust_apt::cache::{Cache, PackageSort};
use synaptic_backend_api::{BackendError, PackageBackend, sort_packages};
use synaptic_core::PackageSummary;

enum Job {
    List(Sender<Result<Vec<PackageSummary>, BackendError>>),
    Shutdown,
}

/// System APT cache, confined to a single worker thread.
pub struct AptBackend {
    tx: Sender<Job>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl AptBackend {
    /// Start the worker and open the system cache on that thread.
    ///
    /// Cache-open failures surface from [`PackageBackend::list_packages`], not from this
    /// function. Thread spawn failure is returned here.
    pub fn open() -> Result<Self, BackendError> {
        let (tx, rx) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("apt-backend".to_string())
            .spawn(move || worker(rx))
            .map_err(|err| BackendError::failed(format!("failed to start apt backend: {err}")))?;
        Ok(Self {
            tx,
            thread: Mutex::new(Some(thread)),
        })
    }
}

impl PackageBackend for AptBackend {
    fn list_packages(&self) -> Result<Vec<PackageSummary>, BackendError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(Job::List(reply_tx))
            .map_err(|_| BackendError::failed("apt backend thread stopped"))?;
        reply_rx
            .recv()
            .map_err(|_| BackendError::failed("apt backend thread stopped"))?
    }
}

impl Drop for AptBackend {
    fn drop(&mut self) {
        let _ = self.tx.send(Job::Shutdown);
        if let Ok(mut slot) = self.thread.lock() {
            if let Some(handle) = slot.take() {
                let _ = handle.join();
            }
        }
    }
}

fn worker(rx: Receiver<Job>) {
    let cache = Cache::new(&[] as &[&str]).map_err(|err| err.to_string());
    while let Ok(job) = rx.recv() {
        match job {
            Job::Shutdown => break,
            Job::List(reply) => {
                let result = match &cache {
                    Ok(cache) => list_from_cache(cache),
                    Err(message) => Err(BackendError::failed(message.clone())),
                };
                let _ = reply.send(result);
            }
        }
    }
}

fn list_from_cache(cache: &Cache) -> Result<Vec<PackageSummary>, BackendError> {
    // `PackageSort::default` excludes virtual packages (no versions).
    let mut rows = Vec::new();
    for pkg in cache.packages(&PackageSort::default()) {
        let Some(version) = pkg.candidate().or_else(|| pkg.installed()) else {
            continue;
        };
        let name = pkg.name().to_string();
        let version = version.version().to_string();
        if name.is_empty() || version.is_empty() {
            continue;
        }
        rows.push(PackageSummary { name, version });
    }
    sort_packages(&mut rows);
    Ok(rows)
}
