use std::path::Path;
use std::sync::Arc;

use xray_object_rawdata::ProvenanceSidecar;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::provenance::level_scene_source::LevelSceneSource;

/// File a decompile reads from outside the level's directory: the game spawn or a library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelSourceFile {
  /// File name for the sidecar, without a path.
  pub name: String,
  /// Bytes, shared between the decompiles of a game's levels.
  pub bytes: Arc<Vec<u8>>,
}

impl LevelSourceFile {
  /// Creates the file `name` from `bytes`.
  pub fn new(name: impl Into<String>, bytes: Vec<u8>) -> Self {
    Self {
      name: name.into(),
      bytes: Arc::new(bytes),
    }
  }

  /// Reads the file at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when it cannot be read.
  pub fn read_from_path(path: &Path) -> XrfResult<Self> {
    let bytes: Vec<u8> = xrf_fs::read(path)
      .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(path)), error.kind()))?;

    Ok(Self::new(ProvenanceSidecar::format_source_name(path), bytes))
  }

  /// Returns the sidecar's record of the file.
  pub(crate) fn get_record(&self) -> LevelSceneSource {
    LevelSceneSource {
      file: self.name.clone(),
      digest: ProvenanceSidecar::get_digest_hex(&self.bytes),
    }
  }
}
