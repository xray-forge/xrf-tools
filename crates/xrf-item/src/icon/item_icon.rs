use serde::Serialize;
use xrf_ltx::Section;
use xrf_vfs::XrayLogicalPath;

use crate::icon::{ItemCells, ItemIconSource};

/// An item's inventory icon: the cells it takes, and the picture drawn over them.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemIcon {
  pub cells: ItemCells,
  pub source: ItemIconSource,
}

impl ItemIcon {
  /// What a section says of having an icon (`$inventory_icon`): that it owns one, which the packing tools then write, or
  /// that it has none; `None` where it says nothing.
  pub fn read_claim(section: &Section) -> Option<bool> {
    section.get_bool("$inventory_icon")
  }

  /// The section a `section` names for how its icon is drawn from a model (`inv_icon_render`), or `None` where it names
  /// none, an empty one clearing an inherited one.
  pub fn read_render(section: &Section) -> Option<&str> {
    section
      .get("inv_icon_render")
      .map(str::trim)
      .filter(|name| !name.is_empty())
  }

  /// The icon of the section `name`, `has_file` saying which files its tree holds; `None` for one taking no cell,
  /// having no picture, or refusing an icon (`$inventory_icon = false`).
  pub fn read(name: &str, section: &Section, has_file: &dyn Fn(&XrayLogicalPath) -> bool) -> Option<Self> {
    if Self::read_claim(section) == Some(false) {
      return None;
    }

    Some(Self {
      cells: ItemCells::read(section)?,
      source: ItemIconSource::find(name, section, has_file)?,
    })
  }
}
