//! Comparison of two trees, and publication of the difference as patch volumes.

pub(crate) mod commands;
mod request;

pub(crate) use request::ArchivesPatchRequest;
