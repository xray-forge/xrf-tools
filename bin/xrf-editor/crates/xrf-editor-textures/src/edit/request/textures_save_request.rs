use serde::{Deserialize, Serialize};

use crate::edit::{TextureContentSave, TextureDescriptorSave};

/// Request to save a texture's descriptor and, when its content changed, the texture.
///
/// Both are written together, so a texture is never left beside a descriptor naming its old format.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesSaveRequest {
  pub descriptor: TextureDescriptorSave,
  pub texture: Option<TextureContentSave>,
}
