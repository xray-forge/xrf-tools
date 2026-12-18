use serde::{Deserialize, Serialize};
use xrf_editor_core::assets::FileStamp;
use xrf_texture::TextureEncodingFormat;

/// What a texture file holds, as the editor names it: the pixels one reading of the file found, as they were stored or
/// encoded again in a format. It says what the file is, never what to do to it, so the page compares it with what the
/// file says and an undo puts it back.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureContent {
  /// The stamp the file carried when the pixels were read, or `None` for a texture with no file of its own.
  pub read: Option<FileStamp>,
  /// The format they are encoded to again, or `None` for the pixels as they were stored.
  pub format: Option<TextureEncodingFormat>,
}
