use serde::Serialize;
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostFileName;
use xrf_ltx::{Ltx, Section};

use crate::equipment::{
  EquipmentGridRect, EquipmentSlotClaim, INVENTORY_ICON_GRID_SQUARE_BASE, LTX_FIELD_INVENTORY_ICON_PATH,
};
use crate::sheet::SpriteRect;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct InventorySpriteDescriptor {
  pub section: String,
  pub custom_icon: Option<String>,
  // X/Y/W/H are not absolute pixel units, just inventory boxes.
  pub x: u32,
  pub y: u32,
  pub w: u32,
  pub h: u32,
}

impl InventorySpriteDescriptor {
  pub fn new_list_from_ltx(ltx: &Ltx) -> Vec<Self> {
    let mut inventory_sections: Vec<Self> = Vec::new();

    for (section_name, section) in ltx {
      if let Some(inventory_section) = Self::new_optional_from_section(section_name, section) {
        inventory_sections.push(inventory_section);
      }
    }

    inventory_sections
  }

  /// Describe the inventory icon of a section, if it declares one.
  ///
  /// A section opts in with `$inventory_icon = true`. Placement alone is not enough here, because this decides what
  /// gets written: the grid fields are also inherited by variants that own no icon file of their own, and packing
  /// those would write art nobody authored. [`crate::EquipmentSprite`] asks the weaker question, for reading.
  pub fn new_optional_from_section<T>(section_name: T, section: &Section) -> Option<Self>
  where
    T: Into<String>,
  {
    if EquipmentSlotClaim::of_section(section) != Some(EquipmentSlotClaim::Declared) {
      return None;
    }

    let rect: EquipmentGridRect = EquipmentGridRect::new_optional_from_section(section)?;

    Some(Self {
      section: section_name.into(),
      custom_icon: section.get(LTX_FIELD_INVENTORY_ICON_PATH).map(Into::into),
      x: rect.x,
      y: rect.y,
      w: rect.w,
      h: rect.h,
    })
  }
}

impl InventorySpriteDescriptor {
  /// The file this icon is stored as on its own, named for its section as spelled.
  ///
  /// # Errors
  ///
  /// Returns an error when the section name is not one host file name.
  pub fn to_host_file_name(&self, extension: XrayExtension) -> XrfResult<HostFileName> {
    Ok(HostFileName::new(&self.section, "Inventory icon section")?.with_extension(extension.as_str()))
  }

  /// Where the icon sits on the inventory grid.
  pub(crate) fn get_grid_rect(&self) -> EquipmentGridRect {
    EquipmentGridRect {
      x: self.x,
      y: self.y,
      w: self.w,
      h: self.h,
    }
  }

  /// Where the icon sits on the sheet, saturating as [`SpriteRect`] does.
  pub(crate) fn get_rect(&self) -> SpriteRect {
    SpriteRect {
      x: self.x.saturating_mul(INVENTORY_ICON_GRID_SQUARE_BASE),
      y: self.y.saturating_mul(INVENTORY_ICON_GRID_SQUARE_BASE),
      w: self.w.saturating_mul(INVENTORY_ICON_GRID_SQUARE_BASE),
      h: self.h.saturating_mul(INVENTORY_ICON_GRID_SQUARE_BASE),
    }
  }
}
