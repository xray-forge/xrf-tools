use std::path::{Path, PathBuf};

use xrf_fs::WrittenFiles;

use crate::provenance::object_provenance::ObjectProvenance;

/// Request to decompile an OGF or `.dm` into an `.object`, with its provenance sidecar beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectDecompileRequest {
  pub source: PathBuf,
  pub destination: PathBuf,
  /// Whether an existing object or sidecar is replaced rather than refused before the source is read.
  pub is_forced: bool,
}

impl ObjectDecompileRequest {
  /// Returns the path of the object's provenance sidecar.
  pub fn get_sidecar_path(&self) -> PathBuf {
    ObjectProvenance::sidecar_path(&self.destination)
  }

  /// Returns the written files, the object and its sidecar.
  pub fn get_outputs(&self) -> WrittenFiles {
    let names: Vec<String> = [self.destination.clone(), self.get_sidecar_path()]
      .iter()
      .filter_map(|path| path.file_name())
      .map(|name| name.to_string_lossy().into_owned())
      .collect();

    WrittenFiles::new(self.destination.parent().unwrap_or_else(|| Path::new("")))
      .with_files(names.iter().map(String::as_str))
  }
}
