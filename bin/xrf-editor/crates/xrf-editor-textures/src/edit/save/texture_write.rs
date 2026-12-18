use std::path::PathBuf;

use xrf_editor_core::assets::FileStamp;
use xrf_thm::ThmFormat;

/// The texture half a save writes: the bytes its document made of the content asked for, bound for the texture the
/// document is of.
pub(crate) struct TextureWrite {
  /// The `.dds` the document read, which is the only file its pixels may replace.
  pub path: PathBuf,
  /// The stamp the editor read there.
  pub expected: Option<FileStamp>,
  pub bytes: Vec<u8>,
  /// The format the descriptor beside it names it by, or `None` where `ETFormat` has no member for it.
  pub descriptor_format: Option<ThmFormat>,
}
