use serde::Deserialize;

use crate::picture::EquipmentPictureSource;

/// Request to copy a picture of a sheet to the clipboard.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentCopyRequest {
  pub source: EquipmentPictureSource,
}
