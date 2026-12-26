use serde::{Deserialize, Serialize};

use crate::edit::{TextureDescriptorForm, TextureSaveTarget};

/// Descriptor part of a save, always written.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureDescriptorSave {
  pub target: TextureSaveTarget,
  pub form: TextureDescriptorForm,
}
