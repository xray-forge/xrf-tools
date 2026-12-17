use std::path::Path;
use std::sync::Arc;

use bytes::Bytes;
use xrf_dds::DdsPng;
use xrf_dltx::DltxDialect;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetWrites};
use xrf_editor_core::session::SessionId;
use xrf_editor_render::{Renderer, WorldState};
use xrf_error::XrfResult;
use xrf_icon_renderer::{IconQuality, IconRenderer, ItemRenders, ItemTree, ModelFiles};
use xrf_item::ItemIconSheet;
use xrf_job::JobHandle;
use xrf_sprite::{EquipmentSheet, EquipmentSheetComposer, EquipmentSheetSlot, ItemIconPictures};

use crate::draft::EquipmentSheetDraftMetadata;
use crate::sprite::EquipmentSpriteOpen;

/// A sheet made from its items and not yet saved.
pub struct EquipmentSheetDraft {
  pub metadata: EquipmentSheetDraftMetadata,
  /// The sheet as a PNG, served to the page as it is held.
  pub preview: Bytes,
  sheet: EquipmentSheet,
}

impl EquipmentSheetDraft {
  /// Makes the sheet of the trees `open` reads for the open sheet `sheet_id`, `density` pixels a cell, as the game
  /// would show their items: a picture of their own, else their model as their configs say it is drawn.
  ///
  /// Waits for `renderer` to draw each model, so it runs off the application's pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the open sheet is not its trees' inventory sheet, the trees' configs do not resolve, the
  /// sheet would be too large or the renderer cannot draw; a cancelled one where `job` is stopped.
  pub fn compose(
    open: &EquipmentSpriteOpen,
    sheet_id: SessionId,
    density: u32,
    assets: &AssetMountState,
    renderer: &Renderer,
    world: &WorldState,
    job: JobHandle,
  ) -> XrfResult<Self> {
    open.require_items()?;

    let tree: ItemTree = ItemTree::read(
      ModelFiles::open(Arc::clone(assets.get_host()), open.roots.clone())?,
      DltxDialect::select(open.is_dltx),
    )?;
    let renders: ItemRenders<'_> = ItemRenders::of_configs(&tree, IconQuality::of_density(density));
    let composer: EquipmentSheetComposer = EquipmentSheetComposer {
      pictures: ItemIconPictures::new(
        tree.files.get_search().clone(),
        ItemIconSheet {
          cell_size: tree.list.cell_size,
        },
      ),
      density,
      job,
    };

    renderer.override_shaders(tree.files.get_search());

    let mut icons: IconRenderer = renderer.attach_icons(world)?;
    let sheet: EquipmentSheet = composer.compose(
      &EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items),
      &|item| renders.find_model(item),
      &mut |item| renders.draw(item, &mut icons),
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
}
