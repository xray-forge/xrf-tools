//! Writing of the selected entries into volumes, and the volumes a destination already holds.
//!
//! - [`alias`] shares identical payloads within a volume.
//! - [`db`] and [`xrfdb`] are the two formats, behind [`ArchiveSetFormat`] and [`ArchiveSetVolume`].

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
