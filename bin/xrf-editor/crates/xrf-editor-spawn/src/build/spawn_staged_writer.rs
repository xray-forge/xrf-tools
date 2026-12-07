use std::path::Path;

use xrf_editor_core::assets::{AssetMountState, AssetWrites};
use xrf_error::{XrfError, XrfResult};
use xrf_spawn::SpawnFile;
use xrf_spawn_builder::SpawnFileWriter;

/// Spawn plugin [`AssetWrites`] for a built game spawn, so publishing it moves the revision an open level and the
/// shared cache read. Dropping it unpublished removes what it staged.
#[derive(Debug, Default)]
pub(crate) struct SpawnStagedWriter {
  writes: AssetWrites,
}

impl SpawnStagedWriter {
  /// Publishes the staged spawn through `assets`.
  ///
  /// # Errors
  ///
  /// As [`AssetWrites::publish`].
  pub(crate) fn publish(self, assets: &AssetMountState) -> XrfResult {
    self
      .writes
      .publish(assets, None)
      .map(drop)
      .map_err(XrfError::new_invalid_error)
  }
}

impl SpawnFileWriter for SpawnStagedWriter {
  fn write(&mut self, path: &Path, file: &SpawnFile) -> XrfResult {
    self
      .writes
      .stage_written(path, |staging| file.write_to_path(&staging))
      .map_err(XrfError::new_invalid_error)
  }
}
