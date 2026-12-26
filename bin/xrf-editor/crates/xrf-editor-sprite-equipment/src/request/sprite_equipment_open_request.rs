use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;

use crate::sprite::EquipmentSpriteOpen;

/// Request to open an equipment sheet.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentOpenRequest {
  pub session_id: SessionId,
  /// Inputs of the opening, kept by the document so a reload can repeat it.
  #[serde(flatten)]
  pub open: EquipmentSpriteOpen,
}
