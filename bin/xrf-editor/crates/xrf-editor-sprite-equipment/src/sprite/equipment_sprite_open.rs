use std::sync::Arc;

use serde::{Deserialize, Serialize};
use xrf_dltx::DltxDialect;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetSource};
use xrf_error::{XrfError, XrfResult};
use xrf_icon_renderer::{ItemRenderChange, ItemRenderEdit, ItemTree, ModelFiles};
use xrf_item::INVENTORY_ICON_SHEET_REFERENCE;
use xrf_ltx_project::LtxTreeEditor;
use xrf_vfs::{XrayInputRecord, XrayLogicalPath, XrayRoots};

use crate::items::{EquipmentItemsRead, EquipmentItemsSaved};
use crate::sprite::EquipmentSheetSource;

/// Everything one opening of a sheet was asked to read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSpriteOpen {
  /// Trees to search, and how each is read.
  pub roots: XrayRoots,
  pub sheet: EquipmentSheetSource,
  /// The `system.ltx` naming what sits on the sheet, a file or an entry point of the roots, or nothing to open it
  /// unannotated.
  pub config: Option<AssetSource>,
  /// Whether to resolve that configuration with the DLTX patch dialect.
  pub is_dltx: bool,
}

impl EquipmentSpriteOpen {
  /// Whether anything this open reads lies in the roots rather than in a file named by its path.
  pub fn reads_roots(&self) -> bool {
    matches!(self.sheet, EquipmentSheetSource::Asset { .. }) || matches!(self.config, Some(AssetSource::Asset { .. }))
  }

  /// Requires the sheet to be the inventory's of the trees searched, whose items then say what lies on it: a loose file
  /// comes with no models.
  ///
  /// # Errors
  ///
  /// Returns an error where it is any other.
  pub fn require_items(&self) -> XrfResult {
    match &self.sheet {
      EquipmentSheetSource::Asset { reference } if reference == INVENTORY_ICON_SHEET_REFERENCE => Ok(()),
      sheet => Err(XrfError::invalid(format!(
        "'{}' was not opened as the inventory sheet of a gamedata folder, so there are no items to make it from",
        sheet.label()
      ))),
    }
  }

  /// The items lying on the sheet, read from the trees as their files stand in `assets`.
  ///
  /// # Errors
  ///
  /// As [`Self::require_items`], and an error when the trees cannot be opened or their configs do not resolve.
  pub fn read_items(&self, assets: &AssetMountState) -> XrfResult<ItemTree> {
    self.read_tree(self.open_files(assets)?)
  }

  /// Writes how `renders` say items are drawn into the configs of the trees as their files stand on disk, all or none,
  /// and answers the files written and the items `sections` as the files say once they are: those following a changed
  /// item change with it. Refused where a file to write is archived, or moves while it is written; an item that cannot
  /// be read after fails alone, as what was written stays written.
  ///
  /// # Errors
  ///
  /// As [`Self::read_items`] and [`ItemRenderEdit::apply`], and an error under DLTX: which patch file should win is not
  /// the editor's to guess.
  pub fn save_renders(
    &self,
    assets: &AssetMountState,
    renders: &[ItemRenderChange],
    sections: &[String],
  ) -> TauriResult<EquipmentItemsSaved> {
    if self.is_dltx {
      return Err(String::from(
        "The configs are patched by DLTX files, where saving how an item is drawn is not supported",
      ));
    }

    assets.search_fresh(&self.roots)?;

    let tree: ItemTree = self.read_tree(self.open_files(assets)?.with_recording(&XrayInputRecord::new()))?;
    let mut editor: LtxTreeEditor<'_> = LtxTreeEditor::new(&tree.configs, tree.files.get_search());

    ItemRenderEdit::new(&tree).apply(&mut editor, renders)?;

    let files: Vec<XrayLogicalPath> = editor.list_files().cloned().collect();

    assets.commit(&editor.into_transaction()?)?;

    Ok(EquipmentItemsSaved {
      files,
      read: EquipmentItemsRead::read_or_fail(&self.read_items(assets), sections),
    })
  }

  fn open_files(&self, assets: &AssetMountState) -> XrfResult<ModelFiles> {
    ModelFiles::open(Arc::clone(assets.get_host()), self.roots.clone())
  }

  fn read_tree(&self, files: ModelFiles) -> XrfResult<ItemTree> {
    self.require_items()?;

    ItemTree::read(files, DltxDialect::select(self.is_dltx))
  }
}
