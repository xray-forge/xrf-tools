use std::collections::BTreeMap;
use std::sync::Arc;

use xrf_game_server::GameFileSystem;

use crate::catalog::game_item_catalog::GameItemCatalog;

/// The tree whose items `GameItemIcons` pictures: what it lists, its files and the shaders it draws with in place of
/// the renderer's.
#[derive(Clone, Copy)]
pub(crate) struct GameItemIconsSource<'a> {
  pub(crate) catalog: &'a Arc<GameItemCatalog>,
  pub(crate) files: &'a GameFileSystem,
  pub(crate) shader_overrides: &'a BTreeMap<String, String>,
}
