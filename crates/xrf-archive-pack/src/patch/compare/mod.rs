//! Comparison of two mounted sides and the types it reports.
//!
//! - [`deferred`] holds the pairs compared by checksum in parallel.

mod archive_patch_change;
mod archive_patch_class;
mod archive_patch_comparison;
mod archive_patch_origin;
mod archive_patch_origins;
mod archive_patch_side;
mod deferred;

pub use archive_patch_change::ArchivePatchChange;
pub use archive_patch_class::ArchivePatchClass;
pub(crate) use archive_patch_comparison::ArchivePatchComparison;
pub use archive_patch_origin::ArchivePatchOrigin;
pub(crate) use archive_patch_origins::ArchivePatchOrigins;
pub use archive_patch_side::ArchivePatchSide;
pub(crate) use deferred::{ArchivePatchDecision, ArchivePatchPending};
