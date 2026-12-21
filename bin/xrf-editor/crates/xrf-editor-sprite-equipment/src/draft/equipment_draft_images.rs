use std::sync::Arc;

use bytes::Bytes;
use image::RgbaImage;
use xrf_collections::{HashMap, OrderedMap};
use xrf_dds::DdsPng;
use xrf_editor_core::content::{ContentHold, ContentId, ContentStore};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Rect;
use xrf_sprite::EquipmentSheet;

/// Every image of a draft as a PNG, held in the content store and named by its bytes, so an image shared by drafts, or
/// drawn again as it was, is held once and the page reads it once.
pub(crate) struct EquipmentDraftImages {
  hold: ContentHold,
  pub(crate) ground: ContentId,
  /// The image of each slot, by its cells.
  slots: OrderedMap<Rect<u32>, ContentId>,
}

impl EquipmentDraftImages {
  /// The images of `sheet`, held by a new holder of `store`. The ground where `ground` names it, and each slot whose
  /// cells `slots` name an image for, are held as the store has them; the rest, and any the store let go, are encoded.
  ///
  /// # Errors
  ///
  /// Returns an error when an image of the sheet cannot be encoded.
  pub(crate) fn hold(
    store: &ContentStore,
    sheet: &EquipmentSheet,
    ground: Option<ContentId>,
    slots: &HashMap<Rect<u32>, ContentId>,
  ) -> XrfResult<Self> {
    let hold: ContentHold = store.hold();
    let mut held: OrderedMap<Rect<u32>, ContentId> = OrderedMap::default();

    for entry in &sheet.entries {
      let cells: Rect<u32> = entry.picture.cells;

      held.insert(cells, Self::put(&hold, &entry.image, slots.get(&cells).copied())?);
    }

    Ok(Self {
      ground: Self::put(&hold, &sheet.ground, ground)?,
      slots: held,
      hold,
    })
  }

  /// The image of the slot in `cells`, one of the sheet these were made of.
  pub(crate) fn of_slot(&self, cells: &Rect<u32>) -> ContentId {
    self.slots[cells]
  }

  /// The PNG `id` names, one of these images of `sheet`: as held, or encoded again where the store let it go.
  ///
  /// # Errors
  ///
  /// Returns an error when none of them has that id, or it cannot be encoded again.
  pub(crate) fn read(&self, sheet: &EquipmentSheet, id: ContentId) -> XrfResult<Bytes> {
    let image: &RgbaImage = if id == self.ground {
      &sheet.ground
    } else {
      &sheet
        .entries
        .iter()
        .find(|entry| self.slots.get(&entry.picture.cells) == Some(&id))
        .ok_or_else(|| XrfError::not_found(format!("The sheet has no image {id}")))?
        .image
    };

    let bytes: Arc<[u8]> = Self::find_or_encode(&self.hold, image, Some(id))?;

    self.hold.put(Arc::clone(&bytes)).map_err(XrfError::internal)?;

    Ok(Bytes::from_owner(bytes))
  }

  fn put(hold: &ContentHold, image: &RgbaImage, known: Option<ContentId>) -> XrfResult<ContentId> {
    hold
      .put(Self::find_or_encode(hold, image, known)?)
      .map_err(XrfError::internal)
  }

  /// `image` as a PNG: as the store holds it under `known`, or encoded where it holds nothing there, which is the same
  /// bytes again.
  fn find_or_encode(hold: &ContentHold, image: &RgbaImage, known: Option<ContentId>) -> XrfResult<Arc<[u8]>> {
    match known.and_then(|id| hold.get(id)) {
      Some(bytes) => Ok(bytes),
      None => Ok(Arc::from(DdsPng::encode(image)?.bytes)),
    }
  }
}
