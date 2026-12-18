use serde::Deserialize;

use crate::picture::EquipmentPictureSource;

/// A picture shown on a sheet put on the clipboard.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentCopyRequest {
  pub source: EquipmentPictureSource,
}
