use std::path::PathBuf;

use xray_thm::ThmFormat;
use xrf_editor_core::assets::FileStamp;

/// Texture bytes a save writes, taken from the open document.
pub(crate) struct TextureWrite {
  /// Path of the document's own `.dds`, the only file its pixels may replace.
  pub path: PathBuf,
  /// Stamp the editor read on the file.
  pub expected: Option<FileStamp>,
  pub bytes: Vec<u8>,
  /// Format for the descriptor, or `None` when `ETFormat` cannot name it.
  pub descriptor_format: Option<ThmFormat>,
}
