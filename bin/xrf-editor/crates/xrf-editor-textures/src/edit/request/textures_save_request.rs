use serde::{Deserialize, Serialize};

use crate::edit::{TextureContentSave, TextureDescriptorSave};

/// What one node's save was asked to write: its descriptor every time, and the texture with it where what it holds
/// changed, so a written texture is never left beside a descriptor naming its old format.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesSaveRequest {
  pub descriptor: TextureDescriptorSave,
  pub texture: Option<TextureContentSave>,
}
