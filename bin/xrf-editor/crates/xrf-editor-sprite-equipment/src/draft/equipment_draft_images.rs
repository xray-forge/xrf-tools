use std::sync::Arc;

use bytes::Bytes;
use image::RgbaImage;
use xrf_collections::{HashMap, OrderedMap};
use xrf_dds::DdsPng;
use xrf_editor_core::content::{ContentHold, ContentId, ContentStore};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Rect;
use xrf_sprite::EquipmentSheet;

/// Images of a draft as PNGs in the content store.
///
/// Each is keyed by its bytes, so an image shared by drafts, or drawn again unchanged, is held and read by the page
/// once.
pub(crate) struct EquipmentDraftImages {
  hold: ContentHold,
  pub(crate) ground: ContentId,
  /// Image of each slot, by its cells.
  slots: OrderedMap<Rect<u32>, ContentId>,
}

impl EquipmentDraftImages {
  /// Stores the images of `sheet` under a new hold of `store`.
  ///
  /// The ground and the slots whose ids are given in `ground` and `slots` are taken from the store. The rest, and any
  /// the store released, are encoded.
  ///
  /// # Errors
  ///
  /// Returns an error when an image cannot be encoded.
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

  /// Returns the image id of the slot at `cells`, which must be a slot of the stored sheet.
  pub(crate) fn of_slot(&self, cells: &Rect<u32>) -> ContentId {
    self.slots[cells]
  }

  /// Returns the PNG of the image `id` of `sheet`, encoded again when the store released it.
  ///
  /// # Errors
  ///
  /// Returns an error when no image has that id, or it cannot be encoded again.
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

  /// Returns the PNG stored under `known`, or encodes `image`, which gives the same bytes.
  fn find_or_encode(hold: &ContentHold, image: &RgbaImage, known: Option<ContentId>) -> XrfResult<Arc<[u8]>> {
    match known.and_then(|id| hold.get(id)) {
      Some(bytes) => Ok(bytes),
      None => Ok(Arc::from(DdsPng::encode(image)?.bytes)),
    }
  }
}
