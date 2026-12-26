use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxDialect, LtxResolution, SYSTEM_LTX_LOGICAL_PATH};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::icon::{ItemIconRender, ItemIconSheet};
use crate::item::Item;

/// Items of one tree, with the layout of its inventory sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemList {
  /// Every item with an icon, in declaration order.
  pub items: Vec<Item>,
  /// Texture of the inventory sheet; the tree may not hold it.
  pub sheet: XrayLogicalPath,
  /// Pixels per sheet cell.
  pub cell_size: u32,
}

impl ItemList {
  /// Reads the items of a tree's `system.ltx`, resolved under `dialect`; `root` names the tree in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when `system.ltx` is missing or does not resolve, or as [`Self::of_configs`] does.
  pub fn read(search: &XraySearch, root: impl AsRef<Path>, dialect: Arc<dyn LtxDialect>) -> XrfResult<Self> {
    Self::of_configs(&Self::read_configs(search, root, dialect)?.ltx, search)
  }

  /// Resolves the configs that declare a tree's items.
  ///
  /// # Errors
  ///
  /// Returns an error when `system.ltx` is missing or does not resolve.
  pub fn read_configs(
    search: &XraySearch,
    root: impl AsRef<Path>,
    dialect: Arc<dyn LtxDialect>,
  ) -> XrfResult<Arc<LtxResolution>> {
    Self::open_configs(search, root, dialect)?.read_resolution(&XrayLogicalPath::new(SYSTEM_LTX_LOGICAL_PATH)?)
  }

  /// Resolves the same configs with field origins, which writing into them needs.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_configs`].
  pub fn explain_configs(
    search: &XraySearch,
    root: impl AsRef<Path>,
    dialect: Arc<dyn LtxDialect>,
  ) -> XrfResult<LtxResolution> {
    Self::open_configs(search, root, dialect)?.resolve_explained(&XrayLogicalPath::new(SYSTEM_LTX_LOGICAL_PATH)?)
  }

  /// Reads the items a resolved `ltx` declares, with `search` telling which icon files the tree holds.
  ///
  /// # Errors
  ///
  /// Returns an error for an invalid sheet cell size, or a key of [`ItemIconRender::DEFAULTS`] that names no category.
  pub fn of_configs(ltx: &Ltx, search: &XraySearch) -> XrfResult<Self> {
    ItemIconRender::require_defaults(ltx)?;

    Ok(Self {
      items: Item::read_all(ltx, &|texture| {
        search.find(texture.as_str()).is_ok_and(|asset| asset.is_some())
      }),
      sheet: ItemIconSheet::locate_texture()?,
      cell_size: ItemIconSheet::read(ltx)?.cell_size,
    })
  }

  /// Returns the item of the section `name`.
  ///
  /// # Errors
  ///
  /// Returns an error when no section of that name has an icon.
  pub fn require(&self, name: &str) -> XrfResult<&Item> {
    self
      .items
      .iter()
      .find(|item| item.section == name)
      .ok_or_else(|| XrfError::not_found(format!("The configs declare no item '{name}' with an icon")))
  }

  fn open_configs(search: &XraySearch, root: impl AsRef<Path>, dialect: Arc<dyn LtxDialect>) -> XrfResult<LtxProject> {
    LtxProject::open_lean_at_search_opt(
      root,
      search,
      None,
      LtxProjectOptions {
        dialect,
        ..LtxProjectOptions::default()
      },
    )
  }
}
