use std::iter;
use std::sync::Arc;

use uuid::Uuid;
use xrf_collections::OrderedMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::Rect;
use xrf_sprite::EquipmentSheet;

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
    let mut slots: OrderedMap<Rect<u32>, EquipmentDraftImage> = OrderedMap::default();

    for entry in &sheet.entries {
      slots.insert(entry.picture.cells, EquipmentDraftImage::encode(&entry.image)?);
    }

    Ok(Self {
      ground: EquipmentDraftImage::encode(&sheet.ground)?,
      slots,
    })
  }

  /// The images of `sheet`, made of `before`, whose images these are: each image the two share is taken from these as
  /// it is, wherever its slot now lies, and only the rest are encoded.
  ///
  /// # Errors
  ///
  /// Returns an error when an image of the sheet cannot be encoded.
  pub(crate) fn encode_after(&self, before: &EquipmentSheet, sheet: &EquipmentSheet) -> XrfResult<Self> {
    let mut slots: OrderedMap<Rect<u32>, EquipmentDraftImage> = OrderedMap::default();

    for entry in &sheet.entries {
      let shared: Option<&EquipmentDraftImage> = before
        .entries
        .iter()
        .find(|it| Arc::ptr_eq(&it.image, &entry.image))
        .map(|it| self.of_slot(&it.picture.cells));
      let image: EquipmentDraftImage = match shared {
        Some(image) => image.clone(),
        None => EquipmentDraftImage::encode(&entry.image)?,
      };

      slots.insert(entry.picture.cells, image);
    }

    Ok(Self {
      ground: if Arc::ptr_eq(&before.ground, &sheet.ground) {
        self.ground.clone()
      } else {
        EquipmentDraftImage::encode(&sheet.ground)?
      },
      slots,
    })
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
