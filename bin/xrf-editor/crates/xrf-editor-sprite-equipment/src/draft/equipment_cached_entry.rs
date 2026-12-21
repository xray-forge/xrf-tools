use xrf_editor_core::content::ContentId;
use xrf_sprite::EquipmentSheetEntry;

/// An entry a draft composed before, found for a slot of the same and laid in its cells.
pub(crate) struct EquipmentCachedEntry {
  pub(crate) entry: EquipmentSheetEntry,
  /// Its image, as the content store names it.
  pub(crate) image: ContentId,
}
