use std::io::Error as IoError;
use std::path::Path;

use xrf_dds::DdsFile;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetWrites, FileStamp};
use xrf_error::{XrfError, XrfResult};
use xrf_texture::TextureFileWriter;

/// Textures plugin [`AssetWrites`] for texture processor output: bump pairs and node file pairs publish together, all
/// or nothing. Dropping it unpublished removes what it staged.
#[derive(Debug, Default)]
pub(crate) struct TextureStagedWriter {
  writes: AssetWrites,
}

impl TextureStagedWriter {
  /// Stages in-memory `bytes` for `path`, such as a descriptor.
  ///
  /// # Errors
  ///
  /// As [`AssetWrites::stage_bytes`].
  pub(crate) fn stage_bytes(&mut self, path: &Path, bytes: &[u8]) -> TauriResult {
    self.writes.stage_bytes(path, bytes)
  }

  /// As [`AssetWrites::expect_unchanged`].
  pub(crate) fn expect_unchanged(&mut self, path: &Path, expected: Option<FileStamp>) {
    self.writes.expect_unchanged(path, expected);
  }

  /// Publishes everything staged, returning every written file.
  ///
  /// # Errors
  ///
  /// As [`AssetWrites::publish`].
  pub(crate) fn publish(self, assets: &AssetMountState) -> TauriResult<Vec<String>> {
    Ok(
      self
        .writes
        .publish(assets, None)?
        .iter()
        .map(|path| path.display().to_string())
        .collect(),
    )
  }
}

impl TextureFileWriter for TextureStagedWriter {
  fn write(&mut self, path: &Path, file: &DdsFile) -> XrfResult {
    self
      .writes
      .stage_with(path, |out| file.write_to(out).map_err(IoError::other))
      .map_err(XrfError::invalid)
  }
}
