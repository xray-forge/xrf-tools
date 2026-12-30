use std::path::Path;
use std::sync::Arc;

use bytes::Bytes;
use xrf_collections::HashMap;
use xrf_editor_core::content::{ContentId, ContentStore};
use xrf_editor_core::session::SessionId;
use xrf_error::{XrfError, XrfResult};
use xrf_icon_renderer::{IconRenderer, ItemRenders, ItemTree};
use xrf_image::RgbaImage;
use xrf_item::{Item, ItemIconRender, ItemIconSheet};
use xrf_job::JobHandle;
use xrf_math::Rect;
use xrf_sprite::{
  EquipmentItemPicture, EquipmentSheet, EquipmentSheetComposer, EquipmentSheetEntry, EquipmentSheetMoves,
  EquipmentSheetSlot, EquipmentSlotEdits, EquipmentSprite, ItemIconPictures,
};

use crate::draft::{
  EquipmentCachedEntry, EquipmentDraftEntry, EquipmentDraftImages, EquipmentSheetDraftMetadata, EquipmentSlotCache,
};

/// Sheet composed from its items and not yet saved.
///
/// Images are keyed by their bytes in the content store, so drafts share equal ones. A draft and every draft redrawn
/// from it share one slot cache.
pub struct EquipmentSheetDraft {
  pub metadata: EquipmentSheetDraftMetadata,
  sheet: EquipmentSheet,
  images: EquipmentDraftImages,
  slot_cache: Arc<EquipmentSlotCache>,
}

impl EquipmentSheetDraft {
  /// Composes the sheet for the open sheet `sheet_id`, at the density of `renders`, with the slots and picks of
  /// `edits`.
  ///
  /// An item shows its own picture when it has one, and otherwise its model rendered with its settings. The call waits
  /// for `icons` to render each model, so it must not run on the application's pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet would be too large, `edits` place an item off the sheet or over another slot, the
  /// renderer cannot draw, or `job` is cancelled.
  pub fn compose(
    store: &ContentStore,
    sheet_id: SessionId,
    renders: &ItemRenders<'_>,
    edits: EquipmentSlotEdits,
    icons: &mut IconRenderer,
    job: JobHandle,
  ) -> XrfResult<Self> {
    let tree: &ItemTree = renders.get_tree();
    let slots: Vec<EquipmentSheetSlot<'_>> = EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items, &edits);
    let sheet: EquipmentSheet = Self::create_composer(tree, renders.get_quality().density, job).compose(
      &slots,
      &|item| renders.find_model(item),
      &mut |item| renders.draw(item, icons),
    )?;
    let sheet: EquipmentSheet = match edits.size {
      Some(size) => sheet.resized(size)?,
      None => sheet,
    };
    let draft: Self = Self::new(store, sheet_id, tree.list.cell_size, sheet, edits)?;

    Self::require_laid(tree, &draft.metadata)?;
    draft.cache_slots(&slots, renders);

    Ok(draft)
  }

  /// Composes a new draft from this one with the current files, `edits` and `renders`.
  ///
  /// The items of `sections` are rendered again, with every item that shares their render settings. A slot with
  /// unchanged items, pick and settings is only moved, one composed before with the same inputs comes from the slot
  /// cache, and the rest are composed. `store` must be the store of this draft.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::compose`], and an error when the tree lacks an item of `sections`.
  pub fn redraw(
    &self,
    store: &ContentStore,
    renders: &ItemRenders<'_>,
    sections: &[String],
    edits: EquipmentSlotEdits,
    icons: &mut IconRenderer,
  ) -> XrfResult<Self> {
    let EquipmentSheetDraftMetadata { sheet_id, density, .. } = self.metadata;
    let tree: &ItemTree = renders.get_tree();
    let mut named: Vec<&ItemIconRender> = Vec::new();

    for section in sections {
      let render: &ItemIconRender = &tree.list.require(section)?.icon_render;

      if matches!(render, ItemIconRender::Section { .. }) {
        named.push(render);
      }
    }

    let is_drawn_alike = |item: &Item| {
      named.contains(&&item.icon_render)
        || tree
          .iter_drawn_as(item)
          .any(|drawn| sections.iter().any(|it| it == drawn))
    };
    let mut composer: EquipmentSheetComposer = Self::create_composer(tree, density, JobHandle::default());
    let slots: Vec<EquipmentSheetSlot<'_>> = EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items, &edits);
    let is_laid_alike: bool = self.metadata.edits.size == edits.size
      && slots.len() == self.sheet.entries.len()
      && slots
        .iter()
        .all(|slot| self.sheet.entries.iter().any(|entry| entry.picture.cells == slot.cells));
    let ground: Arc<RgbaImage> = if is_laid_alike {
      Arc::clone(&self.sheet.ground)
    } else {
      Arc::new(composer.compose_ground(&slots)?)
    };
    let mut entries: Vec<EquipmentSheetEntry> = Vec::with_capacity(slots.len());
    // Images already in the store, by the cells of their slot.
    let mut held_images: HashMap<Rect<u32>, ContentId> = HashMap::default();

    for slot in &slots {
      let held: Option<&EquipmentSheetEntry> = self.sheet.entries.iter().find(|entry| entry.is_composed_as(slot));

      if let Some(entry) = held
        && !slot.items.iter().any(|item| is_drawn_alike(item))
      {
        held_images.insert(slot.cells, self.images.of_slot(&entry.picture.cells));
        entries.push(entry.laid_in(slot.cells));
      } else if let Some(EquipmentCachedEntry { entry, image }) = self.slot_cache.find(slot, renders) {
        held_images.insert(slot.cells, image);
        entries.push(entry);
      } else {
        entries.push(
          composer.compose_entry(slot, &|item| renders.find_model(item), &mut |item| {
            renders.draw(item, icons)
          })?,
        );
      }
    }

    log::info!(
      "Composed {} of {} slot(s) of an equipment sheet again, the rest as composed before, {}",
      slots.len() - held_images.len(),
      slots.len(),
      if is_laid_alike {
        "on the same ground"
      } else {
        "on a ground drawn again"
      }
    );

    let sheet: EquipmentSheet = EquipmentSheet {
      density,
      ground,
      entries,
    };
    let sheet: EquipmentSheet = match (edits.size, is_laid_alike) {
      (Some(size), false) => sheet.resized(size)?,
      _ => sheet,
    };
    let ground: Option<ContentId> = Arc::ptr_eq(&self.sheet.ground, &sheet.ground).then_some(self.images.ground);
    let images: EquipmentDraftImages = EquipmentDraftImages::hold(store, &sheet, ground, &held_images)?;
    let draft: Self = Self::assemble(
      sheet_id,
      tree.list.cell_size,
      sheet,
      images,
      edits,
      Arc::clone(&self.slot_cache),
    );

    Self::require_laid(tree, &draft.metadata)?;
    draft.cache_slots(&slots, renders);

    Ok(draft)
  }

  /// Creates a draft of `sheet` with an empty slot cache, storing its images in `store`.
  ///
  /// The configuration's own cell size is `cell_size` pixels, which may differ from the density of `sheet`.
  ///
  /// # Errors
  ///
  /// Returns an error when an image cannot be encoded.
  pub(crate) fn new(
    store: &ContentStore,
    sheet_id: SessionId,
    cell_size: u32,
    sheet: EquipmentSheet,
    edits: EquipmentSlotEdits,
  ) -> XrfResult<Self> {
    let images: EquipmentDraftImages = EquipmentDraftImages::hold(store, &sheet, None, &HashMap::default())?;

    Ok(Self::assemble(
      sheet_id,
      cell_size,
      sheet,
      images,
      edits,
      EquipmentSlotCache::new(store),
    ))
  }

  fn assemble(
    sheet_id: SessionId,
    cell_size: u32,
    sheet: EquipmentSheet,
    images: EquipmentDraftImages,
    edits: EquipmentSlotEdits,
    slot_cache: Arc<EquipmentSlotCache>,
  ) -> Self {
    Self {
      metadata: EquipmentSheetDraftMetadata {
        sheet_id,
        density: sheet.density,
        cell_size,
        width: sheet.ground.width(),
        height: sheet.ground.height(),
        ground_id: images.ground,
        entries: sheet
          .iter_laid()
          .map(|entry| EquipmentDraftEntry {
            image_id: images.of_slot(&entry.picture.cells),
            picture: entry.picture.clone(),
          })
          .collect(),
        edits,
      },
      sheet,
      images,
      slot_cache,
    }
  }

  /// Returns the image `image_id` as a PNG.
  ///
  /// # Errors
  ///
  /// Returns an error when the draft has no image with that id.
  pub fn read_image(&self, image_id: ContentId) -> XrfResult<Bytes> {
    self.images.read(&self.sheet, image_id)
  }

  /// Caches the composed slots of this sheet; `slots` must be in the order of its entries.
  fn cache_slots(&self, slots: &[EquipmentSheetSlot<'_>], renders: &ItemRenders<'_>) {
    for (slot, entry) in slots.iter().zip(&self.sheet.entries) {
      self
        .slot_cache
        .insert(slot, renders, &entry.picture, self.images.of_slot(&entry.picture.cells));
    }
  }

  /// Encodes the sheet in the format of `path`, a `.dds` or a `.png`, with `pictures` painted over their items.
  ///
  /// All items of the open sheet are passed in `sprites`, in the cells their configs give them.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`EquipmentSheetMoves::new`] and [`EquipmentSheet::encode_painted`], and an error when the
  /// draft was composed with other places than `edits`, since the sheet would contradict the configs.
  pub fn encode(
    &self,
    sprites: &[EquipmentSprite],
    edits: &EquipmentSlotEdits,
    pictures: &[EquipmentItemPicture],
    path: &Path,
  ) -> XrfResult<Vec<u8>> {
    EquipmentSheetMoves::new(sprites, &edits.places, self.metadata.get_size())?;

    if !self.metadata.edits.is_laid_as(edits) {
      return Err(XrfError::invalid(
        "The new sheet was drawn with its items laid otherwise than the save lays them. Save once it is drawn again",
      ));
    }

    let laid: Vec<EquipmentSprite> = EquipmentSprite::new_list_laid(sprites, &edits.places);

    self.sheet.encode_painted(
      path,
      &EquipmentItemPicture::list_patches(pictures, &laid, self.sheet.density)?,
    )
  }

  /// Requires the edits to place every item on the sheet and over no other slot, as a save does.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`EquipmentSheetMoves::new`].
  fn require_laid(tree: &ItemTree, metadata: &EquipmentSheetDraftMetadata) -> XrfResult {
    let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_list_from_ltx(&tree.configs.ltx);

    EquipmentSheetMoves::new(&sprites, &metadata.edits.places, metadata.get_size())?;

    Ok(())
  }

  fn create_composer(tree: &ItemTree, density: u32, job: JobHandle) -> EquipmentSheetComposer {
    EquipmentSheetComposer {
      pictures: ItemIconPictures::new(
        tree.files.get_search().clone(),
        ItemIconSheet {
          cell_size: tree.list.cell_size,
        },
      ),
      density,
      job,
    }
  }
}
