use std::path::Path;

use bytes::Bytes;
use uuid::Uuid;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetWrites};
use xrf_editor_core::session::SessionId;
use xrf_error::XrfResult;
use xrf_icon_renderer::{IconQuality, IconRenderer, ItemRenders, ItemTree};
use xrf_item::{Item, ItemIconRender, ItemIconSheet};
use xrf_job::JobHandle;
use xrf_sprite::{EquipmentSheet, EquipmentSheetComposer, EquipmentSheetEntry, EquipmentSheetSlot, ItemIconPictures};

use crate::draft::{EquipmentDraftEntry, EquipmentDraftImages, EquipmentSheetDraftMetadata};

/// A sheet made from its items and not yet saved. Drafts made of each other share every image they have in common.
pub struct EquipmentSheetDraft {
  pub metadata: EquipmentSheetDraftMetadata,
  sheet: EquipmentSheet,
  images: EquipmentDraftImages,
}

impl EquipmentSheetDraft {
  /// Makes the sheet of `tree` for the open sheet `sheet_id`, `density` pixels a cell, as the game would show its items:
  /// a picture of their own, else their model as their configs say it is drawn.
  ///
  /// Waits for `icons` to draw each model, so it runs off the application's pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet would be too large or the renderer cannot draw; a cancelled one where `job` is
  /// stopped.
  pub fn compose(
    sheet_id: SessionId,
    density: u32,
    tree: &ItemTree,
    icons: &mut IconRenderer,
    job: JobHandle,
  ) -> XrfResult<Self> {
    let renders: ItemRenders<'_> = ItemRenders::of_configs(tree, IconQuality::of_density(density));
    let sheet: EquipmentSheet = Self::create_composer(tree, density, job).compose(
      &EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items),
      &|item| renders.find_model(item),
      &mut |item| renders.draw(item, icons),
    )?;

    Self::new(sheet_id, tree.list.cell_size, sheet)
  }

  /// This sheet with the slots of the item `section` made again as the configs of `tree`, its trees as they now stand,
  /// say it is drawn, and those of every other item drawn by the same section of them.
  ///
  /// # Errors
  ///
  /// As [`Self::compose`], and an error when the tree has no such item or places one where this sheet has no slot.
  pub fn redraw(&self, tree: &ItemTree, section: &str, icons: &mut IconRenderer) -> XrfResult<Self> {
    let EquipmentSheetDraftMetadata { sheet_id, density, .. } = self.metadata;
    let renders: ItemRenders<'_> = ItemRenders::of_configs(tree, IconQuality::of_density(density));
    let render: &ItemIconRender = &tree.list.require(section)?.icon_render;
    let is_drawn_alike = |item: &Item| {
      item.section == section || (matches!(render, ItemIconRender::Section { .. }) && item.icon_render == *render)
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

  /// Writes the sheet to `path`, a `.dds` or a `.png`, through `assets`, so a tree it lands in reads it at once.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` names another kind of file, or the sheet cannot be encoded or written.
  pub fn save(&self, path: &Path, assets: &AssetMountState) -> TauriResult {
    let mut writes: AssetWrites = AssetWrites::default();

    writes.stage_bytes(path, &self.sheet.encode(path)?)?;
    writes.publish(assets, None)?;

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
