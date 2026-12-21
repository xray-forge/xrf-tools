use std::path::Path;
use std::sync::Arc;

use bytes::Bytes;
use image::RgbaImage;
use xrf_collections::HashMap;
use xrf_editor_core::content::{ContentId, ContentStore};
use xrf_editor_core::session::SessionId;
use xrf_error::{XrfError, XrfResult};
use xrf_icon_renderer::{IconRenderer, ItemRenders, ItemTree};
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

/// A sheet made from its items and not yet saved. Its images are held in the content store by their bytes, so drafts
/// share every image they have in common; the drafts redrawn from one made share the slots it and they composed.
pub struct EquipmentSheetDraft {
  pub metadata: EquipmentSheetDraftMetadata,
  sheet: EquipmentSheet,
  images: EquipmentDraftImages,
  slot_cache: Arc<EquipmentSlotCache>,
}

impl EquipmentSheetDraft {
  /// Makes the sheet of the tree of `renders` for the open sheet `sheet_id`, as fine as they are drawn, as the game would
  /// show its items: a picture of their own, else their model drawn as `renders` say; each slot where `edits` lay it,
  /// showing the item picked where one is.
  ///
  /// Waits for `icons` to draw each model, so it runs off the application's pool. Its images are held in `store`.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet would be too large, `edits` lay an item off it or over another slot, or the
  /// renderer cannot draw; a cancelled one where `job` is stopped.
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

  /// This sheet with its slots laid and picked as `edits` say, from the tree of `renders` as its files now stand: a
  /// slot keeping its items, its pick and how they are drawn is moved, one composed as it was before by this sheet or
  /// one it was made of is taken from the content store, and every other is composed again. The items of `sections`
  /// are drawn again as `renders` say, with every other item that follows how one of them is drawn or shares the
  /// section drawing it. Its images are held in `store`, the one this sheet's are.
  ///
  /// # Errors
  ///
  /// As [`Self::compose`], and an error when the tree has no item of `sections`.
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
    // The image each slot already has in the store, by its cells.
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

  /// The draft of `sheet`, made for the open sheet `sheet_id` with its items as `edits` lay them, where the
  /// configuration reads `cell_size` pixels a cell; its images are held in `store`, and it caches no slot yet.
  ///
  /// # Errors
  ///
  /// Returns an error when one of its images cannot be encoded.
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

  /// The image `image_id` names, as a PNG.
  ///
  /// # Errors
  ///
  /// Returns an error when none of its images has that id.
  pub fn read_image(&self, image_id: ContentId) -> XrfResult<Bytes> {
    self.images.read(&self.sheet, image_id)
  }

  /// Caches each of `slots`, the slots this sheet was composed of in its order, with its items drawn as `renders` say.
  fn cache_slots(&self, slots: &[EquipmentSheetSlot<'_>], renders: &ItemRenders<'_>) {
    for (slot, entry) in slots.iter().zip(&self.sheet.entries) {
      self
        .slot_cache
        .insert(slot, renders, &entry.picture, self.images.of_slot(&entry.picture.cells));
    }
  }

  /// The sheet as the file `path` names it, a `.dds` or a `.png`, where `edits` lay its items and its cells as it was
  /// drawn, with `pictures` painted over the items given them; `sprites` are every item of the open sheet as its
  /// configs lay them.
  ///
  /// # Errors
  ///
  /// As [`EquipmentSheetMoves::new`] and [`EquipmentSheet::encode_painted`], and an error where it was drawn with its
  /// items laid otherwise, as the configs would say one thing and the sheet another.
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

  /// Requires the edits of `metadata` to lay the items of `tree` on the sheet it describes and over no other slot, as a
  /// save would.
  ///
  /// # Errors
  ///
  /// As [`EquipmentSheetMoves::new`].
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
