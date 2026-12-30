use std::path::Path;

use xrf_error::XrfResult;
use xrf_fs::StagedBatch;
use xrf_gltf::GltfContent;
use xrf_vfs::XrayLogicalPath;

/// Stages what an import writes below its destination.
pub(crate) struct ModelStaging<'a> {
  pub(crate) destination: &'a Path,
  pub(crate) batch: &'a StagedBatch,
}

impl ModelStaging<'_> {
  /// Stages a glTF file, with its arrays when they are beside it.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be written.
  pub(crate) fn stage_content(&self, place: &XrayLogicalPath, content: &GltfContent) -> XrfResult {
    self.stage(place, &content.bytes)?;

    if let Some(buffer) = &content.buffer {
      let target = self
        .destination
        .join(place.to_host_relative_path())
        .with_file_name(&buffer.path);

      self.batch.stage_creating_directories(&target, &buffer.bytes)?;
    }

    Ok(())
  }

  /// Gives up the file at `place`, if it was staged.
  pub(crate) fn discard(&self, place: &XrayLogicalPath) {
    self
      .batch
      .discard(&self.destination.join(place.to_host_relative_path()));
  }

  /// Stages a file.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be written.
  pub(crate) fn stage(&self, place: &XrayLogicalPath, bytes: &[u8]) -> XrfResult {
    self
      .batch
      .stage_creating_directories(&self.destination.join(place.to_host_relative_path()), bytes)?;

    Ok(())
  }
}
