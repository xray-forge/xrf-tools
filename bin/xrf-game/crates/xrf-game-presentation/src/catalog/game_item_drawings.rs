use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_overlay::OverlayImage;
use xrf_icon_renderer::{IconModel, IconRenderConfig, ModelFiles};

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::render::game_icon_drawer::GameIconDrawer;

/// Draws items' pictures from models, each as its configs say. Slow work for a worker thread, never the main
/// one: it waits for the renderer to draw each not kept from before.
pub(crate) struct GameItemDrawings {
  pub(crate) catalog: Arc<GameItemCatalog>,
  pub(crate) files: ModelFiles,
  pub(crate) drawer: Arc<GameIconDrawer>,
  /// Pixels a cell of a picture spans.
  pub(crate) density: u32,
  /// How the renderer draws (`GameIconDrawer::hash_drawing`).
  pub(crate) drawing: [u8; 32],
}

impl GameItemDrawings {
  /// Draws the item of `section`.
  ///
  /// # Errors
  ///
  /// Returns an error when the catalog lists no such item, its configs keep it from being drawn, its model does not
  /// read or shows nothing, or the renderer cannot draw.
  pub(crate) fn draw(&self, section: &str) -> XrfResult<OverlayImage> {
    let GameCatalogItem { item, render, .. } = self
      .catalog
      .get(section)
      .ok_or_else(|| XrfError::not_found(format!("The catalog lists no item '{section}'")))?;
    let render: &IconRenderConfig = render
      .as_ref()
      .ok_or_else(|| XrfError::not_found("Its configs keep it from being drawn from a model"))?;

    self.drawer.draw(
      &IconModel::read_item(item, render, &self.files)?,
      &render.to_settings(self.density),
      item.icon.cells,
      self.drawing,
    )
  }
}
