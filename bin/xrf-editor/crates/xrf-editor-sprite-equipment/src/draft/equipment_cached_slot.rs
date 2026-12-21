use xrf_editor_core::content::ContentId;
use xrf_icon_renderer::{IconRenderConfig, ItemRenders};
use xrf_math::Rect;
use xrf_sprite::{EquipmentSheetPicture, EquipmentSheetSlot};

/// A slot as a draft composed it, with all it was composed of: composing a slot of the same again makes the same.
pub(crate) struct EquipmentCachedSlot {
  pub(crate) picture: EquipmentSheetPicture,
  /// Its image, as the content store names it.
  pub(crate) image: ContentId,
  /// Where its configs lay it, which what a slot keeps of the sheet is read from.
  read: Rect<u32>,
  /// How each of its items was drawn, in their order.
  renders: Vec<Option<Result<IconRenderConfig, String>>>,
}

impl EquipmentCachedSlot {
  /// `slot` composed as `picture` showing `image`, with its items drawn as `renders` say.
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

  /// Whether composing `slot` with its items drawn as `renders` say makes this again, wherever it lies.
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
