//! Comparison of two mounted sides and the patch volumes written from it.
//!
//! - [`config`] holds the patching configuration and its file formats.
//! - [`world`] mounts one side as the engine would see it.
//! - [`compare`] finds the differences between the sides.
//! - [`events`] reports the decisions of a run.

pub(crate) mod compare;
pub(crate) mod config;
pub(crate) mod events;
pub(crate) mod world;

mod archive_patch_options;
mod archive_patch_publication;
mod archive_patch_result;
mod archive_patcher;

#[cfg(test)]
mod tests;

pub use archive_patch_options::ArchivePatchOptions;
pub use archive_patch_publication::ArchivePatchPublication;
pub use archive_patch_result::ArchivePatchResult;
pub use archive_patcher::ArchivePatcher;
