use crate::volume::name_table::ArchiveNameTable;

/// Entry point, when the volume has metadata, and name table read from a `.db` volume's chunks.
pub(crate) struct ArchiveHeader {
  pub(crate) entry_point: Option<String>,
  pub(crate) name_table: ArchiveNameTable,
}
