use serde::{Deserialize, Serialize};
use xrf_editor_core::assets::FileStamp;
use xrf_texture::TextureEncodingFormat;

/// Content of a texture file: the pixels of one reading, as stored or encoded again in a format.
///
/// It describes a state, not an operation, so the page can compare it with the file and undo can restore it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureContent {
  /// Stamp of the file when the pixels were read, or `None` for a texture without its own file.
  pub read: Option<FileStamp>,
  /// Format the pixels are encoded in again, or `None` for the pixels as stored.
  pub format: Option<TextureEncodingFormat>,
}
