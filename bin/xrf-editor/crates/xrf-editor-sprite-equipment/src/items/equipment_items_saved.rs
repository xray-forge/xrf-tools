use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::items::EquipmentItemsRead;

/// Files written by a save, and the requested items read again after it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItemsSaved {
  pub files: Vec<XrayLogicalPath>,
  pub read: EquipmentItemsRead,
}
