use serde::{Deserialize, Serialize};

use crate::edit::{
  TextureContentSave, TextureDescriptorForm, TextureEditTargets, TextureSaveAsBump, TextureSaveAsTarget,
};

/// Request to save an edited texture under a new name.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesSaveAsRequest {
  pub target: TextureSaveAsTarget,
  /// Edited descriptor, written as the copy's descriptor.
  pub form: TextureDescriptorForm,
  /// Files of the original as the editor read them; the copy is refused when either has changed since.
  pub sources: TextureEditTargets,
  /// Changed content of the copy's texture, or `None` to copy the original's.
  pub texture: Option<TextureContentSave>,
  pub bump: TextureSaveAsBump,
  /// Whether to replace existing files with the copy's names.
  pub is_forced: bool,
}
