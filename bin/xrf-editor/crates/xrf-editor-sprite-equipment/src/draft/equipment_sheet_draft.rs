use std::path::Path;
use std::sync::Arc;

use bytes::Bytes;
use image::RgbaImage;
use uuid::Uuid;
use xrf_editor_core::session::SessionId;
use xrf_error::{XrfError, XrfResult};
use xrf_icon_renderer::{IconRenderer, ItemRenders, ItemTree};
use xrf_item::{Item, ItemIconRender, ItemIconSheet};
use xrf_job::JobHandle;
use xrf_sprite::{
  EquipmentItemPicture, EquipmentSheet, EquipmentSheetComposer, EquipmentSheetEntry, EquipmentSheetMoves,
  EquipmentSheetSlot, EquipmentSlotEdits, EquipmentSprite, ItemIconPictures,
};

use crate::draft::{EquipmentDraftEntry, EquipmentDraftImages, EquipmentSheetDraftMetadata};

/// A sheet made from its items and not yet saved. Drafts made of each other share every image they have in common.
pub struct EquipmentSheetDraft {
  pub metadata: EquipmentSheetDraftMetadata,
  sheet: EquipmentSheet,
  images: EquipmentDraftImages,
}

impl EquipmentSheetDraft {
  /// Makes the sheet of the tree of `renders` for the open sheet `sheet_id`, as fine as they are drawn, as the game would
  /// show its items: a picture of their own, else their model drawn as `renders` say; each slot where `edits` lay it,
  /// showing the item picked where one is.
  ///
  /// Waits for `icons` to draw each model, so it runs off the application's pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet would be too large, `edits` lay an item off it or over another slot, or the
  /// renderer cannot draw; a cancelled one where `job` is stopped.
  pub fn compose(
    sheet_id: SessionId,
    renders: &ItemRenders<'_>,
    edits: EquipmentSlotEdits,
    icons: &mut IconRenderer,
    job: JobHandle,
  ) -> XrfResult<Self> {
    let tree: &ItemTree = renders.get_tree();
    let sheet: EquipmentSheet = Self::create_composer(tree, renders.get_quality().density, job).compose(
      &EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items, &edits),
      &|item| renders.find_model(item),
      &mut |item| renders.draw(item, icons),
    )?;
    let sheet: EquipmentSheet = match edits.size {
      Some(size) => sheet.resized(size)?,
      None => sheet,
    };
    let draft: Self = Self::new(sheet_id, tree.list.cell_size, sheet, edits)?;

    Self::require_laid(tree, &draft.metadata)?;

    Ok(draft)
  }

  /// This sheet with its slots laid and picked as `edits` say, from the tree of `renders` as its files now stand: a
  /// slot keeping its items, its pick and how they are drawn is moved, and every other composed again. The items of
  /// `sections` are drawn again as `renders` say, with every other item that follows how one of them is drawn or shares
  /// the section drawing it.
  ///
  /// # Errors
  ///
  /// As [`Self::compose`], and an error when the tree has no item of `sections`.
  pub fn redraw(
    &self,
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
    let mut relaid: usize = 0;

    for slot in &slots {
      let held: Option<&EquipmentSheetEntry> = self.sheet.entries.iter().find(|entry| entry.is_composed_as(slot));

      entries.push(match held {
        Some(entry) if !slot.items.iter().any(|item| is_drawn_alike(item)) => {
          relaid += 1;
          entry.laid_in(slot.cells)
        }
        _ => composer.compose_entry(slot, &|item| renders.find_model(item), &mut |item| {
          renders.draw(item, icons)
        })?,
      });
    }

    log::info!(
      "Drew {} of {} slot(s) of an equipment sheet again, the rest laid as drawn, {}",
      slots.len() - relaid,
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
    let images: EquipmentDraftImages = self.images.encode_after(&self.sheet, &sheet)?;
    let draft: Self = Self::assemble(sheet_id, tree.list.cell_size, sheet, images, edits);

    Self::require_laid(tree, &draft.metadata)?;

    Ok(draft)
  }

  /// The draft of `sheet`, made for the open sheet `sheet_id` with its items as `edits` lay them, where the
  /// configuration reads `cell_size` pixels a cell.
  ///
  /// # Errors
  ///
  /// Returns an error when one of its images cannot be encoded.
  pub(crate) fn new(
    sheet_id: SessionId,
    cell_size: u32,
    sheet: EquipmentSheet,
    edits: EquipmentSlotEdits,
  ) -> XrfResult<Self> {
    let images: EquipmentDraftImages = EquipmentDraftImages::encode(&sheet)?;

    Ok(Self::assemble(sheet_id, cell_size, sheet, images, edits))
  }

  fn assemble(
    sheet_id: SessionId,
    cell_size: u32,
    sheet: EquipmentSheet,
    images: EquipmentDraftImages,
    edits: EquipmentSlotEdits,
  ) -> Self {
    Self {
      metadata: EquipmentSheetDraftMetadata {
        sheet_id,
        density: sheet.density,
        cell_size,
        width: sheet.ground.width(),
        height: sheet.ground.height(),
        ground_id: images.ground.id,
        entries: sheet
          .iter_laid()
          .map(|entry| EquipmentDraftEntry {
            image_id: images.of_slot(&entry.picture.cells).id,
            picture: entry.picture.clone(),
          })
          .collect(),
        edits,
      },
      sheet,
      images,
    }
  }

  /// The image `image_id` names, as a PNG.
  ///
  /// # Errors
  ///
  /// Returns an error when none of its images has that id.
  pub fn read_image(&self, image_id: Uuid) -> XrfResult<Bytes> {
    Ok(self.images.require(image_id)?.preview.clone())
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
