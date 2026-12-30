use std::path::Path;

use xray_spawn::SpawnFile;
use xray_spawn_builder::SpawnFileWriter;
use xrf_editor_core::assets::{AssetMountState, AssetWrites};
use xrf_error::{XrfError, XrfResult};

/// Staged [`AssetWrites`] of a built game spawn, whose publish moves the revision that open levels and the shared cache
/// read. Dropping the writer unpublished removes the staged file.
#[derive(Debug, Default)]
pub(crate) struct SpawnStagedWriter {
  writes: AssetWrites,
}

impl SpawnStagedWriter {
  /// Publishes the staged spawn through `assets`.
  ///
  /// # Errors
  ///
  /// Returns the error of [`AssetWrites::publish`].
  pub(crate) fn publish(self, assets: &AssetMountState) -> XrfResult {
    self.writes.publish(assets, None).map(drop).map_err(XrfError::invalid)
  }
}

impl SpawnFileWriter for SpawnStagedWriter {
  fn write(&mut self, path: &Path, file: &SpawnFile) -> XrfResult {
    self
      .writes
      .stage_written(path, |staging| file.write_to_path(&staging))
      .map_err(XrfError::invalid)
  }
}
