use std::path::Path;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_fs::StagedBatch;
use xrf_gltf::GltfContent;
use xrf_job::parallel::prelude::*;
use xrf_vfs::XrayLogicalPath;

/// Stages what an import writes below its destination, and leaves the files that are the same there already.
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

      self.stage_file(&target, &buffer.bytes)?;
    }

    Ok(())
  }

  /// Gives up the files at `places` that were staged.
  pub(crate) fn discard(&self, places: &[&XrayLogicalPath]) {
    self.batch.discard(
      &places
        .iter()
        .map(|it| self.destination.join(it.to_host_relative_path()))
        .collect(),
    );
  }

  /// Stages texts by their places, side by side.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be written.
  pub(crate) fn stage_texts(&self, texts: &BTreeMap<XrayLogicalPath, String>) -> XrfResult {
    texts
      .par_iter()
      .try_for_each(|(place, text)| self.stage(place, text.as_bytes()))
  }

  /// Stages a file.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be written.
  pub(crate) fn stage(&self, place: &XrayLogicalPath, bytes: &[u8]) -> XrfResult {
    self.stage_file(&self.destination.join(place.to_host_relative_path()), bytes)
  }

  /// Stages the file `target`, unless it has these bytes already: a replaced file waits for its disk.
  fn stage_file(&self, target: &Path, bytes: &[u8]) -> XrfResult {
    if xrf_fs::read(target).is_ok_and(|it| it == bytes) {
      return Ok(());
    }

    self.batch.stage_creating_directories(target, bytes)?;

    Ok(())
  }
}
