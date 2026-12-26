use xrf_editor_core::content::ContentId;
use xrf_sprite::EquipmentSheetEntry;

/// Entry found in the slot cache, moved to the cells of the slot it was found for.
pub(crate) struct EquipmentCachedEntry {
  pub(crate) entry: EquipmentSheetEntry,
  /// Id of the image in the content store.
  pub(crate) image: ContentId,
}
