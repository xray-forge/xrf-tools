//! How selected entries become volumes: where each lands, what it shares, and how each volume format writes it.
//!
//! [`ArchivePublishedSet`] is the other direction — what the destination already holds under the run's own name,
//! which is both what a run refuses to overwrite and what a failed run takes back.
//!
//! - [`alias`] — payloads already written to a volume, which an identical file points at instead of repeating.
//! - [`db`], [`xrfdb`] — the two formats, behind [`ArchiveSetFormat`] and [`ArchiveSetVolume`].

mod alias;
mod archive_encoded_entry;
mod archive_published_set;
mod archive_set_format;
mod archive_set_volume;
mod archive_volume_writer;
mod db;
mod xrfdb;

pub(crate) use alias::{ArchiveAlias, ArchiveAliasCandidate, ArchiveAliasTable};
pub(crate) use archive_encoded_entry::ArchiveEncodedEntry;
pub(crate) use archive_published_set::ArchivePublishedSet;
pub(crate) use archive_set_format::ArchiveSetFormat;
pub(crate) use archive_set_volume::ArchiveSetVolume;
pub(crate) use archive_volume_writer::ArchiveVolumeWriter;
pub(crate) use db::DbSetFormat;
pub(crate) use xrfdb::XrfdbSetFormat;
