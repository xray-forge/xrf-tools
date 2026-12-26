use xrf_archive::ArchiveDataRoot;

/// Key an index uses for archived files.
pub(crate) enum IndexKey<'a> {
  /// Logical path under one installation's gamedata; files registered outside it have none.
  Logical(&'a ArchiveDataRoot),
  /// Project name, which every file has.
  Name,
}
