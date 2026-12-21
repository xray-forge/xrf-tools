use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_editor_core::content::{ContentHold, ContentId, ContentStore};
use xrf_icon_renderer::{IconPicture, ItemRenders};
use xrf_sprite::{EquipmentSheetEntry, EquipmentSheetPicture, EquipmentSheetSlot};

use crate::draft::{EquipmentCachedEntry, EquipmentCachedSlot};

/// The slots a made sheet and every draft redrawn from it composed, so composing one again as it was, as undoing an
/// edit of how its items look does, takes its image from the content store instead of drawing them again.
///
/// A slot is kept while the store holds its image. It can always be drawn again, so the store's budget bounds it like
/// any content, least recently reached first, and nothing else does. Making the sheet again starts another, as that
/// draws from the files as they now stand.
pub(crate) struct EquipmentSlotCache {
  hold: ContentHold,
  slots: Mutex<Vec<EquipmentCachedSlot>>,
}

impl EquipmentSlotCache {
  /// A cache holding its images in `store`, empty.
  pub(crate) fn new(store: &ContentStore) -> Arc<Self> {
    Arc::new(Self {
      hold: store.hold(),
      slots: Mutex::default(),
    })
  }

  /// The entry composing `slot` with its items drawn as `renders` say makes, where one composed so is kept, laid in
  /// its cells.
  pub(crate) fn find(&self, slot: &EquipmentSheetSlot<'_>, renders: &ItemRenders<'_>) -> Option<EquipmentCachedEntry> {
    let (picture, id): (EquipmentSheetPicture, ContentId) = self
      .lock()
      .iter()
      .find(|it| it.is_composed_as(slot, renders))
      .map(|it| (it.picture.clone(), it.image))?;
    // Decoded unlocked, as other redraws of the sheet look it up meanwhile.
    let Some(image) = self.hold.get(id).and_then(|bytes| IconPicture::decode_png(&bytes).ok()) else {
      self.lock().retain(|it| it.image != id);

      return None;
    };

    Some(EquipmentCachedEntry {
      entry: EquipmentSheetEntry {
        picture: EquipmentSheetPicture {
          cells: slot.cells,
          ..picture
        },
        image: Arc::new(image),
      },
      image: id,
    })
  }

  /// Keeps `slot` as composed into `picture` showing `image`, with its items drawn as `renders` say, where the store
  /// still holds that image and no slot of the same is kept.
  pub(crate) fn insert(
    &self,
    slot: &EquipmentSheetSlot<'_>,
    renders: &ItemRenders<'_>,
    picture: &EquipmentSheetPicture,
    image: ContentId,
  ) {
    let mut slots: MutexGuard<'_, Vec<EquipmentCachedSlot>> = self.lock();

    if slots.iter().any(|it| it.is_composed_as(slot, renders)) {
      return;
    }

    // Shared with the draft that holds it, so it stays held once that draft goes.
    if let Some(bytes) = self.hold.get(image)
      && self.hold.put(bytes).is_ok()
    {
      slots.push(EquipmentCachedSlot::new(slot, renders, picture.clone(), image));
    }
  }

  fn lock(&self) -> MutexGuard<'_, Vec<EquipmentCachedSlot>> {
    self.slots.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
