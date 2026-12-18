use serde::{Deserialize, Serialize};
use xrf_editor_core::assets::FileStamp;
use xrf_editor_core::session::SessionId;

use crate::encoding::TextureContent;

/// The texture half of a save: what the texture is to hold, made of what its document keeps, written over the texture
/// the document is of.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureContentSave {
  /// The document keeping the pixels and encodes the content is made of.
  pub document_id: SessionId,
  pub content: TextureContent,
  /// The stamp the editor read on the texture, or `None` where it saw none.
  pub expected: Option<FileStamp>,
}
