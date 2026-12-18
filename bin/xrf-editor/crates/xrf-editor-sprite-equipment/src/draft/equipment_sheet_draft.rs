use std::path::Path;

use bytes::Bytes;
use uuid::Uuid;
use xrf_editor_core::session::SessionId;
use xrf_error::XrfResult;
use xrf_icon_renderer::{IconRenderer, ItemRenders, ItemTree};
use xrf_item::{Item, ItemIconRender, ItemIconSheet, ItemPlaceChange};
use xrf_job::JobHandle;
use xrf_sprite::{
  EquipmentSheet, EquipmentSheetComposer, EquipmentSheetEntry, EquipmentSheetMoves, EquipmentSheetSlot,
  EquipmentSprite, ItemIconPictures,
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
  /// show its items: a picture of their own, else their model drawn as `renders` say.
  ///
  /// Waits for `icons` to draw each model, so it runs off the application's pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet would be too large or the renderer cannot draw; a cancelled one where `job` is
  /// stopped.
  pub fn compose(
    sheet_id: SessionId,
    renders: &ItemRenders<'_>,
    icons: &mut IconRenderer,
    job: JobHandle,
  ) -> XrfResult<Self> {
    let tree: &ItemTree = renders.get_tree();
    let sheet: EquipmentSheet = Self::create_composer(tree, renders.get_quality().density, job).compose(
      &EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items),
      &|item| renders.find_model(item),
      &mut |item| renders.draw(item, icons),
    )?;

    Self::new(sheet_id, tree.list.cell_size, sheet)
  }

  /// This sheet with the slots of the items `sections` made again as `renders` say they are drawn, the tree of those as
  /// its files now stand, and of every other item that follows how one of them is drawn or shares the section drawing
  /// it.
  ///
  /// # Errors
  ///
  /// As [`Self::compose`], and an error when the tree has no such item or places one where this sheet has no slot.
  pub fn redraw(&self, renders: &ItemRenders<'_>, sections: &[String], icons: &mut IconRenderer) -> XrfResult<Self> {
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
    let slots: Vec<EquipmentSheetSlot<'_>> = EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items)
      .into_iter()
      .filter(|slot| slot.items.iter().any(|item| is_drawn_alike(item)))
      .collect();
    let entries: Vec<EquipmentSheetEntry> = Self::create_composer(tree, density, JobHandle::default())
      .compose_entries(&slots, &|item| renders.find_model(item), &mut |item| {
        renders.draw(item, icons)
      })?;
    let (mut sheet, mut images) = (self.sheet.clone(), self.images.clone());

    for entry in entries {
      images.insert(&entry)?;
      sheet.replace(entry)?;
    }

    Ok(Self::assemble(sheet_id, tree.list.cell_size, sheet, images))
  }

  /// The draft of `sheet`, made for the open sheet `sheet_id`, where the configuration reads `cell_size` pixels a cell.
  ///
  /// # Errors
  ///
  /// Returns an error when one of its images cannot be encoded.
  pub(crate) fn new(sheet_id: SessionId, cell_size: u32, sheet: EquipmentSheet) -> XrfResult<Self> {
    let images: EquipmentDraftImages = EquipmentDraftImages::encode(&sheet)?;

    Ok(Self::assemble(sheet_id, cell_size, sheet, images))
  }

  fn assemble(sheet_id: SessionId, cell_size: u32, sheet: EquipmentSheet, images: EquipmentDraftImages) -> Self {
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

  /// The sheet with the slots `places` move as the file `path` names it, a `.dds` or a `.png`; `sprites` are every item
  /// of the open sheet as its configs lay them.
  ///
  /// # Errors
  ///
  /// As [`EquipmentSheetMoves::new`] and [`EquipmentSheet::encode`].
  pub fn encode_moved(
    &self,
    sprites: &[EquipmentSprite],
    places: &[ItemPlaceChange],
    path: &Path,
  ) -> XrfResult<Vec<u8>> {
    let EquipmentSheetDraftMetadata {
      density, width, height, ..
    } = self.metadata;

    EquipmentSheetMoves::new(sprites, places, width / density, height / density)?
      .apply(&self.sheet)
      .encode(path)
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
