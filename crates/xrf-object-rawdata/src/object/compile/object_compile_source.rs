use std::path::Path;

use crate::provenance::provenance_sidecar::ProvenanceSidecar;

/// Origin of a compiled OGF, written into its description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectCompileSource {
  /// Source `.object` file.
  pub source_file: String,
  /// Tool that compiled the file.
  pub convertor: String,
  /// Seconds since the Unix epoch.
  pub built_at: u64,
}

impl ObjectCompileSource {
  /// Tool name of a compile from a file.
  const CONVERTOR: &'static str = "xrf-tools";

  /// Creates the origin of an OGF compiled from the object at `path`.
  ///
  /// It holds the file name, the tool name and no time, so it is the same wherever and whenever the object compiles.
  pub fn of_file(path: &Path) -> Self {
    Self {
      source_file: ProvenanceSidecar::format_source_name(path),
      convertor: String::from(Self::CONVERTOR),
      built_at: 0,
    }
  }
}
