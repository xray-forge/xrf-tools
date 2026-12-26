use serde::Serialize;
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostFileName;
use xrf_item::{ItemIconSheet, ItemPlaceChange};
use xrf_ltx::{Ltx, Section};
use xrf_math::Rect;

use crate::equipment::EquipmentSlotClaim;

/// Section with an icon on an equipment sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSprite {
  pub section: String,
  pub claim: EquipmentSlotClaim,
  /// Path of the section's icon when it overrides `<section>.dds` beside the source.
  pub custom_icon: Option<String>,
  /// Engine identity of the config whose header declares the section, where the resolution recorded one.
  pub origin: Option<String>,
  /// Rectangle of the icon on the sheet, in cells.
  pub cells: Rect<u32>,
}

impl EquipmentSprite {
  /// Field naming the file a section's icon is read from, instead of `<section>.dds` in the source directory.
  const ICON_PATH_KEY: &'static str = "$inventory_icon_path";

  /// Returns every section of a resolved config that occupies a slot, in declaration order.
  pub fn new_list_from_ltx(ltx: &Ltx) -> Vec<Self> {
    ltx
      .iter()
      .filter_map(|(name, section)| Self::new_optional_from_section(name, section))
      .collect()
  }

  /// Returns `sprites` in their order, each in the cells `changes` give it, or its own.
  pub fn new_list_laid(sprites: &[Self], changes: &[ItemPlaceChange]) -> Vec<Self> {
    sprites
      .iter()
      .map(|sprite| Self {
        cells: changes
          .iter()
          .find(|change| change.section == sprite.section)
          .map_or(sprite.cells, |change| change.place),
        ..sprite.clone()
      })
      .collect()
  }

  /// Returns the sprites the packing tools act on, whose slots are [`EquipmentSlotClaim::Declared`].
  ///
  /// Variants inherit the grid fields of the section that owns the art, so placement alone would pack art nobody
  /// authored.
  pub(crate) fn new_declared_list_from_ltx(ltx: &Ltx) -> Vec<Self> {
    let mut sprites: Vec<Self> = Self::new_list_from_ltx(ltx);

    sprites.retain(|sprite| sprite.claim == EquipmentSlotClaim::Declared);

    sprites
  }

  /// Returns the slot of a section, or `None` when it occupies none.
  ///
  /// Placement alone qualifies: no shipped section with a complete grid is an abstract base. Resolved lookups see
  /// inherited fields, so an upgrade or `_nimble` variant reports its base weapon's slot, where the engine draws it.
  pub(crate) fn new_optional_from_section(name: &str, section: &Section) -> Option<Self> {
    let claim: EquipmentSlotClaim = EquipmentSlotClaim::of_section(section)?;
    let cells: Rect<u32> = ItemIconSheet::read_cells(section)?;

    Some(Self {
      section: String::from(name),
      claim,
      custom_icon: section.get(Self::ICON_PATH_KEY).map(Into::into),
      origin: section.get_origin().map(Into::into),
      cells,
    })
  }

  /// Returns the name of the icon's own file, its section name as spelled.
  ///
  /// # Errors
  ///
  /// Returns an error when the section name is not one host file name.
  pub(crate) fn to_host_file_name(&self, extension: XrayExtension) -> XrfResult<HostFileName> {
    Ok(HostFileName::new(&self.section, "Inventory icon section")?.with_extension(extension.as_str()))
  }
}
