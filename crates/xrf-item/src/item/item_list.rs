use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use xrf_error::XrfResult;
use xrf_ltx::{LtxDialect, LtxResolution, SYSTEM_LTX_LOGICAL_PATH};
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
    let project: LtxProject = LtxProject::open_lean_at_search_opt(
      root,
      search,
      None,
      LtxProjectOptions {
        dialect,
        ..LtxProjectOptions::default()
      },
    )?;
    let system: Arc<LtxResolution> = project.read_resolution(&XrayLogicalPath::new(SYSTEM_LTX_LOGICAL_PATH)?)?;

    Ok(Self {
      items: Item::read_all(&system.ltx, &|texture| {
        search.find(texture.as_str()).is_ok_and(|asset| asset.is_some())
      }),
      sheet: ItemIconSheet::locate_texture()?,
      cell_size: ItemIconSheet::read(&system.ltx)?.cell_size,
    })
  }
}
