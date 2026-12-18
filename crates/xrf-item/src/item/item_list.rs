use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxDialect, LtxResolution, SYSTEM_LTX_LOGICAL_PATH};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::icon::{ItemIconRender, ItemIconSheet};
use crate::item::Item;

/// The items of one tree, and the sheet those without a picture of their own lie on.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemList {
  /// Every item with an icon, in the order the configs declare them.
  pub items: Vec<Item>,
  /// The texture of the inventory sheet; whether the tree holds it is not looked up.
  pub sheet: XrayLogicalPath,
  /// Pixels a cell spans on that sheet.
  pub cell_size: u32,
}

impl ItemList {
  /// Reads the items `system.ltx` resolves to within `search` under `dialect`, naming `root` in what fails.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree has no such config, it cannot be resolved, or it declares a sheet no icon can be
  /// read from.
  pub fn read(search: &XraySearch, root: impl AsRef<Path>, dialect: Arc<dyn LtxDialect>) -> XrfResult<Self> {
    Self::of_configs(&Self::read_configs(search, root, dialect)?.ltx, search)
  }

  /// Resolves the configs items are declared in, for a caller that reads more of them than the items.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree has no such config or it cannot be resolved.
  pub fn read_configs(
    search: &XraySearch,
    root: impl AsRef<Path>,
    dialect: Arc<dyn LtxDialect>,
  ) -> XrfResult<Arc<LtxResolution>> {
    Self::open_configs(search, root, dialect)?.read_resolution(&XrayLogicalPath::new(SYSTEM_LTX_LOGICAL_PATH)?)
  }

  /// The same with where each field was written, for a caller that writes into them.
  ///
  /// # Errors
  ///
  /// As [`Self::read_configs`].
  pub fn explain_configs(
    search: &XraySearch,
    root: impl AsRef<Path>,
    dialect: Arc<dyn LtxDialect>,
  ) -> XrfResult<LtxResolution> {
    Self::open_configs(search, root, dialect)?.resolve_explained(&XrayLogicalPath::new(SYSTEM_LTX_LOGICAL_PATH)?)
  }

  /// The items a resolved `ltx` declares, `search` saying which icons its tree holds.
  ///
  /// # Errors
  ///
  /// Returns an error when it declares a sheet no icon can be read from, or names in [`ItemIconRender::DEFAULTS`] what
  /// is no category.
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

  /// The item the section `name` declares.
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
