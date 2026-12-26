//! Sharing of identical payloads within one volume.

mod archive_alias;
mod archive_alias_candidate;
mod archive_alias_table;

pub(crate) use archive_alias::ArchiveAlias;
pub(crate) use archive_alias_candidate::ArchiveAliasCandidate;
pub(crate) use archive_alias_table::ArchiveAliasTable;
