use crate::pack::source::{ArchivePackNameTable, ArchivePackOmissions};

/// Selection made by [`crate::pack::source::ArchivePackSourceCollector`].
#[derive(Debug)]
pub(crate) struct ArchivePackSource {
  /// Selected files and directories, one row per engine name.
  pub(crate) names: ArchivePackNameTable,
  /// Files and directories the rules left out.
  pub(crate) omitted: ArchivePackOmissions,
}
