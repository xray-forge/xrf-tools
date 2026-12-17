use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::items::EquipmentItemsRead;

/// What a save of how items are drawn wrote, and those items as the files say once it did.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItemsSaved {
  pub files: Vec<XrayLogicalPath>,
  pub read: EquipmentItemsRead,
}
