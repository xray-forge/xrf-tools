use std::path::Path;

use crate::provenance::provenance_sidecar::ProvenanceSidecar;

/// Where a compiled OGF says it came from, its description's own lines: the source file, and what built it when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectCompileSource {
  /// The `.object` it was compiled from.
  pub source_file: String,
  /// The tool that compiled it.
  pub convertor: String,
  /// Seconds since the Unix epoch.
  pub built_at: u64,
}

impl ObjectCompileSource {
  /// What a compile from a file names as the tool.
  const CONVERTOR: &'static str = "xrf-tools";

  /// The description of an OGF compiled from the object at `path`, the same wherever the object stands and whenever and
  /// with whichever build it compiles: the file's name, the tool's, and no time.
  pub fn of_file(path: &Path) -> Self {
    Self {
      source_file: ProvenanceSidecar::format_source_name(path),
      convertor: String::from(Self::CONVERTOR),
      built_at: 0,
    }
  }
}
