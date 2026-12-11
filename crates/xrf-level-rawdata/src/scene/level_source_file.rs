use std::path::Path;
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_object_rawdata::ProvenanceSidecar;

use crate::provenance::level_scene_source::LevelSceneSource;

/// A file a level's decompile reads from outside the level's directory: the game spawn, or one of the game's libraries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelSourceFile {
  /// The name the sidecar records it by, without a path.
  pub name: String,
  /// Its bytes, shared by the decompiles of a game's every level.
  pub bytes: Arc<Vec<u8>>,
}

impl LevelSourceFile {
  /// The file `name` holding `bytes`.
  pub fn new(name: impl Into<String>, bytes: Vec<u8>) -> Self {
    Self {
      name: name.into(),
      bytes: Arc::new(bytes),
    }
  }

  /// The file at `path`, under its own name.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when it cannot be read.
  pub fn read_from_path(path: &Path) -> XrfResult<Self> {
    let bytes: Vec<u8> = std::fs::read(path)
      .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(path)), error.kind()))?;

    Ok(Self::new(ProvenanceSidecar::format_source_name(path), bytes))
  }

  /// What the sidecar records of it.
  pub(crate) fn get_record(&self) -> LevelSceneSource {
    LevelSceneSource {
      file: self.name.clone(),
      sha256: ProvenanceSidecar::get_sha256_hex(&self.bytes),
    }
  }
}
