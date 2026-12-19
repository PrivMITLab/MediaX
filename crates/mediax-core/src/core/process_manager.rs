//! Re-export of the process manager for ergonomic imports.
//!
//! The full implementation lives in `downloader` because the manager and
//! the runner share the `Child` type and cancellation semantics.

pub use crate::core::downloader::ProcessManager;
