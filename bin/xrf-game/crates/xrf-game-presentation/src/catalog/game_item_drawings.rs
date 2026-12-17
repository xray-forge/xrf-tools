use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_overlay::OverlayImage;
use xrf_icon_renderer::{IconModel, IconSettings, ModelFiles};
use xrf_item::Item;

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::render::game_icon_drawer::GameIconDrawer;

/// Draws items' pictures from their models, each as its category is seen. Slow work for a worker thread, never the main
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
  /// Returns an error when the catalog lists no such item, its model does not read or shows nothing, or the renderer
  /// cannot draw.
  pub(crate) fn draw(&self, section: &str) -> XrfResult<OverlayImage> {
    let item: &Item = self
      .catalog
      .get(section)
      .map(|GameCatalogItem { item, .. }| item)
      .ok_or_else(|| XrfError::not_found(format!("The catalog lists no item '{section}'")))?;

    self.drawer.draw(
      &IconModel::read_item(item, &self.files)?,
      &IconSettings::of_category(item.category, self.density),
      item.icon.cells,
      self.drawing,
    )
  }
}
