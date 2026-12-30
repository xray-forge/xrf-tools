use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_objects::EntityName;
use xrf_game_overlay::OverlayImage;
use xrf_icon_renderer::{IconModel, IconQuality, IconRenderConfig, ModelFiles};

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::render::game_icon_drawer::GameIconDrawer;

/// Draws items' pictures from models as their configs say.
///
/// It belongs on a worker thread, since it waits for the renderer to draw each picture that is not cached.
pub(crate) struct GameItemDrawings {
  pub(crate) catalog: Arc<GameItemCatalog>,
  pub(crate) files: ModelFiles,
  pub(crate) drawer: Arc<GameIconDrawer>,
  pub(crate) quality: IconQuality,
  /// Hash of the shaders the renderer draws with (`GameIconDrawer::hash_shaders`).
  pub(crate) shaders: [u8; 16],
}

impl GameItemDrawings {
  /// Draws the item of `entity`.
  ///
  /// # Errors
  ///
  /// Returns an error when the catalog lists no such item, its configs forbid drawing it, its model does not read or
  /// shows nothing, or the renderer cannot draw.
  pub(crate) fn draw(&self, entity: &EntityName) -> XrfResult<OverlayImage> {
    let GameCatalogItem {
      item,
      render,
      hidden_nodes,
      ..
    } = self
      .catalog
      .get(entity)
      .ok_or_else(|| XrfError::not_found(format!("The catalog lists no item '{entity}'")))?;
    let render: &IconRenderConfig = render
      .as_ref()
      .ok_or_else(|| XrfError::not_found("Its configs keep it from being drawn from a model"))?;

    self.drawer.draw(
      &IconModel::read_item_without(item, render, &self.files, |bone| {
        hidden_nodes.iter().any(|node| node.eq_ignore_ascii_case(bone))
      })?,
      &render.to_settings(self.quality),
      item.icon.cells,
      self.shaders,
    )
  }
}
