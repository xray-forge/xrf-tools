use crate::volume::name_table::ArchiveNameTable;

/// What a volume's header chunks declare: its `[header] entry_point`, if it carries metadata, and its name table.
pub(crate) struct ArchiveHeader {
  pub(crate) entry_point: Option<String>,
  pub(crate) name_table: ArchiveNameTable,
}
