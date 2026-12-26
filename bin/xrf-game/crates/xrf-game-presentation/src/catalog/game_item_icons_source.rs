use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_server::GameFileSystem;

use crate::catalog::game_item_catalog::GameItemCatalog;

/// Tree whose items `GameItemIcons` pictures: its catalog, its files and its overrides of the renderer's shaders.
#[derive(Clone, Copy)]
pub(crate) struct GameItemIconsSource<'a> {
  pub(crate) catalog: &'a Arc<GameItemCatalog>,
  pub(crate) files: &'a GameFileSystem,
  pub(crate) shader_overrides: &'a BTreeMap<String, String>,
}
