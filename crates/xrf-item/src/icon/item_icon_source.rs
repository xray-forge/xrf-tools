use serde::Serialize;
use xrf_math::Rect;
use xrf_vfs::{XrayAssetType, XrayLogicalPath};

use crate::icon::{ItemIconDeclaration, ItemIconRender};

/// Directory of pictures rendered from models, below the textures; each file is named after its item's section.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDERED_ITEM_ICON_DIRECTORY: &str = "ui\\item_icons";

/// Source of an item's picture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ItemIconSource {
  /// Whole texture named by the section's `inv_icon`; the tree may not hold it.
  File { texture: XrayLogicalPath },
  /// Whole texture rendered from the item's model, found by the section's name.
  Rendered { texture: XrayLogicalPath },
  /// Cells of the inventory sheet.
  Sheet { cells: Rect<u32> },
  /// No picture, only a section saying how to draw one from the model (`inv_icon_render`).
  Model,
}

impl ItemIconSource {
  /// Finds the picture of the item of section `name`: its own file, a rendered file that `has_file` finds, its place on
  /// the sheet, or [`Self::Model`] when `inv_icon_render` names a section, in that order.
  pub fn find(
    name: &str,
    declaration: ItemIconDeclaration<'_>,
    has_file: &dyn Fn(&XrayLogicalPath) -> bool,
  ) -> Option<Self> {
    if let Some(reference) = declaration.texture.map(str::trim).filter(|it| !it.is_empty()) {
      return Self::locate(reference).map(|texture| Self::File { texture });
    }

    Self::locate(&format!("{RENDERED_ITEM_ICON_DIRECTORY}\\{name}"))
      .filter(has_file)
      .map(|texture| Self::Rendered { texture })
      .or_else(|| declaration.sheet.map(|cells| Self::Sheet { cells }))
      .or_else(|| matches!(declaration.render, ItemIconRender::Section { .. }).then_some(Self::Model))
  }

  fn locate(reference: &str) -> Option<XrayLogicalPath> {
    XrayAssetType::Dds.get_rules()?.locate(reference).ok()
  }
}
