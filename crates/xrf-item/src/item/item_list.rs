use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxDialect, LtxResolution, SYSTEM_LTX_LOGICAL_PATH};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::icon::ItemIconSheet;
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
    let project: LtxProject = LtxProject::open_lean_at_search_opt(
      root,
      search,
      None,
      LtxProjectOptions {
        dialect,
        ..LtxProjectOptions::default()
      },
    )?;

    project.read_resolution(&XrayLogicalPath::new(SYSTEM_LTX_LOGICAL_PATH)?)
  }

  /// The items a resolved `ltx` declares, `search` saying which icons its tree holds.
  ///
  /// # Errors
  ///
  /// Returns an error when it declares a sheet no icon can be read from.
  pub fn of_configs(ltx: &Ltx, search: &XraySearch) -> XrfResult<Self> {
    Ok(Self {
      items: Item::read_all(ltx, &|texture| {
        search.find(texture.as_str()).is_ok_and(|asset| asset.is_some())
      }),
      sheet: ItemIconSheet::locate_texture()?,
      cell_size: ItemIconSheet::read(ltx)?.cell_size,
    })
  }
}
