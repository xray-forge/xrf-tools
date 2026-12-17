use std::iter;

use uuid::Uuid;
use xrf_collections::OrderedMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::Rect;
use xrf_sprite::{EquipmentSheet, EquipmentSheetEntry};

use crate::draft::EquipmentDraftImage;

/// Every image of a draft. Those it has in common with the draft it was made of are shared, not encoded again.
#[derive(Clone)]
pub(crate) struct EquipmentDraftImages {
  pub(crate) ground: EquipmentDraftImage,
  /// The image of each slot, by its cells.
  slots: OrderedMap<Rect<u32>, EquipmentDraftImage>,
}

impl EquipmentDraftImages {
  /// # Errors
  ///
  /// Returns an error when an image of the sheet cannot be encoded.
  pub(crate) fn encode(sheet: &EquipmentSheet) -> XrfResult<Self> {
    let mut images: Self = Self {
      ground: EquipmentDraftImage::encode(&sheet.ground)?,
      slots: OrderedMap::default(),
    };

    for entry in &sheet.entries {
      images.insert(entry)?;
    }

    Ok(images)
  }

  /// Takes the image of `entry` in place of the one its slot had.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be encoded.
  pub(crate) fn insert(&mut self, entry: &EquipmentSheetEntry) -> XrfResult {
    self
      .slots
      .insert(entry.picture.cells, EquipmentDraftImage::encode(&entry.image)?);

    Ok(())
  }

  /// The image of the slot in `cells`, one of the sheet these were made of.
  pub(crate) fn of_slot(&self, cells: &Rect<u32>) -> &EquipmentDraftImage {
    &self.slots[cells]
  }

  /// # Errors
  ///
  /// Returns an error when none of them has that id.
  pub(crate) fn require(&self, id: Uuid) -> XrfResult<&EquipmentDraftImage> {
    iter::once(&self.ground)
      .chain(self.slots.values())
      .find(|image| image.id == id)
      .ok_or_else(|| XrfError::not_found(format!("The sheet has no image {id}")))
  }
}
