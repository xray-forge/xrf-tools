use xrf_editor_core::content::ContentId;
use xrf_icon_renderer::{IconRenderConfig, ItemRenders};
use xrf_math::Rect;
use xrf_sprite::{EquipmentSheetPicture, EquipmentSheetSlot};

/// Composed slot with everything it was composed from; the same inputs give the same picture.
pub(crate) struct EquipmentCachedSlot {
  pub(crate) picture: EquipmentSheetPicture,
  /// Id of the image in the content store.
  pub(crate) image: ContentId,
  /// Cells the configs give the slot, read for the pixels it keeps from the sheet.
  read: Rect<u32>,
  /// Render settings of each item, in item order.
  renders: Vec<Option<Result<IconRenderConfig, String>>>,
}

impl EquipmentCachedSlot {
  /// Creates the cached slot for `slot`, composed as `picture` with the image `image`.
  pub(crate) fn new(
    slot: &EquipmentSheetSlot<'_>,
    renders: &ItemRenders<'_>,
    picture: EquipmentSheetPicture,
    image: ContentId,
  ) -> Self {
    Self {
      picture,
      image,
      read: slot.read,
      renders: slot
        .items
        .iter()
        .map(|item| renders.get_render(item).cloned())
        .collect(),
    }
  }

  /// Returns whether composing `slot` with `renders` gives this picture again, wherever the slot lies.
  pub(crate) fn is_composed_as(&self, slot: &EquipmentSheetSlot<'_>, renders: &ItemRenders<'_>) -> bool {
    let cells: Rect<u32> = self.picture.cells;

    self.picture.is_composed_as(slot)
      && self.read == slot.read
      && (cells.width, cells.height) == (slot.cells.width, slot.cells.height)
      && self
        .renders
        .iter()
        .map(Option::as_ref)
        .eq(slot.items.iter().map(|item| renders.get_render(item)))
  }
}
