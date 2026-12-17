use std::path::Path;

use bytes::Bytes;
use xrf_dds::DdsPng;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetWrites};
use xrf_editor_core::session::SessionId;
use xrf_error::XrfResult;
use xrf_icon_renderer::{IconQuality, IconRenderer, ItemRenders, ItemTree};
use xrf_item::{Item, ItemIconRender, ItemIconSheet};
use xrf_job::JobHandle;
use xrf_sprite::{EquipmentSheet, EquipmentSheetComposer, EquipmentSheetSlot, ItemIconPictures};

use crate::draft::EquipmentSheetDraftMetadata;

/// A sheet made from its items and not yet saved.
pub struct EquipmentSheetDraft {
  pub metadata: EquipmentSheetDraftMetadata,
  /// The sheet as a PNG, served to the page as it is held.
  pub preview: Bytes,
  sheet: EquipmentSheet,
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

    Self::new(sheet_id, density, tree.list.cell_size, sheet)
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
    let sheet: EquipmentSheet = Self::create_composer(tree, density, JobHandle::default()).recompose(
      self.sheet.clone(),
      &slots,
      &|item| renders.find_model(item),
      &mut |item| renders.draw(item, icons),
    )?;

    Self::new(sheet_id, density, tree.list.cell_size, sheet)
  }

  /// The draft of `sheet`, made for the open sheet `sheet_id` with `density` pixels a cell, where the configuration
  /// reads `cell_size`.
  ///
  /// # Errors
  ///
  /// Returns an error when its picture cannot be encoded.
  pub(crate) fn new(sheet_id: SessionId, density: u32, cell_size: u32, sheet: EquipmentSheet) -> XrfResult<Self> {
    Ok(Self {
      metadata: EquipmentSheetDraftMetadata {
        sheet_id,
        density,
        cell_size,
        width: sheet.image.width(),
        height: sheet.image.height(),
        pictures: sheet.pictures.clone(),
      },
      preview: Bytes::from(DdsPng::encode(&sheet.image)?.bytes),
      sheet,
    })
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
