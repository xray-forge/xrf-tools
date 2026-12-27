use serde::Serialize;
use xrf_ltx::{LtxSectionRead, Section};
use xrf_vfs::XrayLogicalPath;

use crate::icon::{ItemCells, ItemIconDeclaration, ItemIconRender, ItemIconSource};

/// Inventory icon of an item: its size in cells and the source of its picture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemIcon {
  pub cells: ItemCells,
  pub source: ItemIconSource,
}

impl ItemIcon {
  /// Returns `$inventory_icon`: whether the section owns an icon, which the packing tools then write, or `None` when
  /// unset.
  pub fn read_claim(section: &impl LtxSectionRead) -> Option<bool> {
    section.get_bool("$inventory_icon")
  }

  /// Reads the icon of the section `name`, with `has_file` telling which files the tree holds.
  ///
  /// Returns `None` for a section without cells or a picture, or with `$inventory_icon = false`.
  pub fn read(name: &str, section: &Section, has_file: &dyn Fn(&XrayLogicalPath) -> bool) -> Option<Self> {
    if Self::read_claim(section) == Some(false) {
      return None;
    }

    let cells: ItemCells = ItemCells::read(section)?;
    let render: ItemIconRender = ItemIconRender::read(section);

    Some(Self {
      cells,
      source: ItemIconSource::find(name, ItemIconDeclaration::read(section, &render), has_file)?,
    })
  }
}
