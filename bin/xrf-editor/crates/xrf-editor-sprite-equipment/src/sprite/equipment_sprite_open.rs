use std::sync::Arc;

use serde::{Deserialize, Serialize};
use xrf_dltx::DltxDialect;
use xrf_editor_core::assets::{AssetMountState, AssetSource};
use xrf_error::{XrfError, XrfResult};
use xrf_icon_renderer::{ItemTree, ModelFiles};
use xrf_item::INVENTORY_ICON_SHEET_REFERENCE;
use xrf_ltx::SYSTEM_LTX_LOGICAL_PATH;
use xrf_vfs::{XrayInputRecord, XrayRoots};

use crate::sprite::EquipmentSheetSource;

/// Logical path of the config that names the sheet's items in a game's data.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const EQUIPMENT_CONFIG_LOGICAL_PATH: &str = SYSTEM_LTX_LOGICAL_PATH;

/// Inputs of opening an equipment sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSpriteOpen {
  /// Roots to search, with their mount modes.
  pub roots: XrayRoots,
  pub sheet: EquipmentSheetSource,
  /// The `system.ltx` that names the sheet's items, a file or an entry point of the roots, or `None` to open the sheet
  /// without items.
  pub config: Option<AssetSource>,
  /// Whether to resolve the configuration with the DLTX patch dialect.
  pub is_dltx: bool,
}

impl EquipmentSpriteOpen {
  /// Returns whether the sheet or its configuration lies in the roots.
  pub fn reads_roots(&self) -> bool {
    matches!(self.sheet, EquipmentSheetSource::Asset { .. }) || matches!(self.config, Some(AssetSource::Asset { .. }))
  }

  /// Requires the sheet to be the inventory sheet of the roots, whose items can be listed and have models.
  ///
  /// # Errors
  ///
  /// Returns an error for any other sheet.
  pub fn require_items(&self) -> XrfResult {
    match &self.sheet {
      EquipmentSheetSource::Asset { reference } if reference == INVENTORY_ICON_SHEET_REFERENCE => Ok(()),
      sheet => Err(XrfError::invalid(format!(
        "'{}' was not opened as the inventory sheet of a gamedata folder, so there are no items to make it from",
        sheet.label()
      ))),
    }
  }

  /// Reads the sheet's items from the current files of the roots.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::require_items`], and an error when the roots cannot be opened or their configs do
  /// not resolve.
  pub fn read_items(&self, assets: &AssetMountState) -> XrfResult<ItemTree> {
    self.read_tree(self.open_files(assets)?)
  }

  /// Reads the sheet's items as [`Self::read_items`] does, recording the files read into `record`.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_items`].
  pub fn read_items_recording(&self, assets: &AssetMountState, record: &XrayInputRecord) -> XrfResult<ItemTree> {
    self.read_tree(self.open_files(assets)?.with_recording(record))
  }

  fn open_files(&self, assets: &AssetMountState) -> XrfResult<ModelFiles> {
    ModelFiles::open(Arc::clone(assets.get_host()), self.roots.clone())
  }

  fn read_tree(&self, files: ModelFiles) -> XrfResult<ItemTree> {
    self.require_items()?;

    ItemTree::read(files, DltxDialect::select(self.is_dltx))
  }
}
