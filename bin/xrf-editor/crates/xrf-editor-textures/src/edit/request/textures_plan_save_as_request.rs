use serde::{Deserialize, Serialize};

use crate::edit::{TextureDescriptorForm, TextureSaveAsBump, TextureSaveAsTarget};

/// Request for the plan of a Save as, without writing.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesPlanSaveAsRequest {
  pub target: TextureSaveAsTarget,
  /// Edited descriptor, whose bump and detail names the plan checks.
  pub form: TextureDescriptorForm,
  pub bump: TextureSaveAsBump,
}
