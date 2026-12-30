use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_editor_core::content::{ContentHold, ContentId, ContentStore};
use xrf_icon_renderer::ItemRenders;
use xrf_image::PngFile;
use xrf_sprite::{EquipmentSheetEntry, EquipmentSheetPicture, EquipmentSheetSlot};

use crate::draft::{EquipmentCachedEntry, EquipmentCachedSlot};

/// Slots composed for a draft and every draft redrawn from it, so an undone edit reuses its image instead of rendering
/// it again.
///
/// A slot stays cached while the store holds its image; only the store's budget limits the cache. Composing the sheet
/// anew starts another cache, since the files may have changed.
pub(crate) struct EquipmentSlotCache {
  hold: ContentHold,
  slots: Mutex<Vec<EquipmentCachedSlot>>,
}

impl EquipmentSlotCache {
  /// Creates an empty cache with images in `store`.
  pub(crate) fn new(store: &ContentStore) -> Arc<Self> {
    Arc::new(Self {
      hold: store.hold(),
      slots: Mutex::default(),
    })
  }

  /// Finds the slot composed from the same inputs, moved to the cells of `slot`.
  pub(crate) fn find(&self, slot: &EquipmentSheetSlot<'_>, renders: &ItemRenders<'_>) -> Option<EquipmentCachedEntry> {
    let (picture, id): (EquipmentSheetPicture, ContentId) = self
      .lock()
      .iter()
      .find(|it| it.is_composed_as(slot, renders))
      .map(|it| (it.picture.clone(), it.image))?;
    // Decoded without the lock, so other redraws can use the cache meanwhile.
    let Some(image) = self.hold.get(id).and_then(|bytes| PngFile::decode(&bytes).ok()) else {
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

  /// Caches `slot`, composed as `picture` with the image `image`.
  ///
  /// Nothing is added when the store no longer holds the image or an equal slot is cached.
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

    // Held by the cache too, so the image outlives the draft.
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
