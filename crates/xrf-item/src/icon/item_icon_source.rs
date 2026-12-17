use serde::Serialize;
use xrf_ltx::Section;
use xrf_math::Rect;
use xrf_vfs::{XrayAssetType, XrayLogicalPath};

use crate::icon::{ItemIconRender, ItemIconSheet};

/// Where the pictures rendered from models lie, under the textures, each named for its item's section.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDERED_ITEM_ICON_DIRECTORY: &str = "ui\\item_icons";

/// Where an item's picture comes from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ItemIconSource {
  /// The whole of a texture the section names for itself (`inv_icon`); whether a tree holds it is not looked up.
  File { texture: XrayLogicalPath },
  /// The whole of a texture rendered from the item's model, found by its section.
  Rendered { texture: XrayLogicalPath },
  /// These cells of the inventory sheet.
  Sheet { cells: Rect<u32> },
  /// No picture of any kind: the section says how to draw one from a model (`inv_icon_render`), and nothing else shows.
  Model,
}

impl ItemIconSource {
  /// Finds the picture of the section `name`: its own file, else one rendered from its model where `has_file` finds it,
  /// else its place on the sheet, else none but what its model draws, where it says how.
  pub(crate) fn find(name: &str, section: &Section, has_file: &dyn Fn(&XrayLogicalPath) -> bool) -> Option<Self> {
    if let Some(reference) = section.get("inv_icon").map(str::trim).filter(|it| !it.is_empty()) {
      return Self::locate(reference).map(|texture| Self::File { texture });
    }

    Self::locate(&format!("{RENDERED_ITEM_ICON_DIRECTORY}\\{name}"))
      .filter(has_file)
      .map(|texture| Self::Rendered { texture })
      .or_else(|| ItemIconSheet::read_cells(section).map(|cells| Self::Sheet { cells }))
      .or_else(|| matches!(ItemIconRender::read(section), ItemIconRender::Section { .. }).then_some(Self::Model))
  }

  fn locate(reference: &str) -> Option<XrayLogicalPath> {
    XrayAssetType::Dds.get_rules()?.locate(reference).ok()
  }
}
