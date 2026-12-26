use serde::{Deserialize, Serialize};
use xrf_editor_core::assets::FileStamp;
use xrf_editor_core::session::SessionId;

use crate::encoding::TextureContent;

/// New content of the texture in a save, taken from its open document.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureContentSave {
  /// Open document holding the pixels and encodes.
  pub document_id: SessionId,
  pub content: TextureContent,
  /// Stamp the editor read on the texture, or `None` when there was no file.
  pub expected: Option<FileStamp>,
}
