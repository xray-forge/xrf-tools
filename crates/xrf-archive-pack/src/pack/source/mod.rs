//! Selection of the entries to pack and the source of their payloads.
//!
//! - [`names`] registers the engine names and refuses collisions.
//! - [`omissions`] records what the selection rules left out.

mod archive_pack_entry;
mod archive_pack_origin;
mod archive_pack_payloads;
mod archive_pack_source;
mod archive_pack_source_collector;
mod names;
mod omissions;

pub(crate) use archive_pack_entry::ArchivePackEntry;
pub(crate) use archive_pack_origin::ArchivePackOrigin;
pub(crate) use archive_pack_payloads::ArchivePackPayloads;
pub(crate) use archive_pack_source::ArchivePackSource;
pub(crate) use archive_pack_source_collector::ArchivePackSourceCollector;
pub(crate) use names::{ArchivePackNameCollision, ArchivePackNameTable};
pub(crate) use omissions::ArchivePackOmissions;
pub use omissions::{ArchivePackExcludedDirectory, ArchivePackSkipReason, ArchivePackSkippedFile};
