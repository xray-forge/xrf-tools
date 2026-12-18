use serde::Serialize;
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostFileName;
use xrf_item::{ItemIconSheet, ItemPlaceChange};
use xrf_ltx::{Ltx, Section};
use xrf_math::Rect;

use crate::equipment::EquipmentSlotClaim;

/// A section that occupies part of an equipment sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSprite {
  pub section: String,
  pub claim: EquipmentSlotClaim,
  /// Where the section reads its icon from, when it overrides the default of `<section>.dds` beside the source.
  pub custom_icon: Option<String>,
  /// Engine identity of the config whose header declared the section, where the resolution stamped one.
  pub origin: Option<String>,
  /// Where its icon lies on the sheet, in cells.
  pub cells: Rect<u32>,
}

impl EquipmentSprite {
  /// Names where the icon of a section is read from, instead of `<section>.dds` in the source directory.
  const ICON_PATH_KEY: &'static str = "$inventory_icon_path";

  /// Every section of a resolved config that occupies a slot, in the order the config declares them.
  pub fn new_list_from_ltx(ltx: &Ltx) -> Vec<Self> {
    ltx
      .iter()
      .filter_map(|(name, section)| Self::new_optional_from_section(name, section))
      .collect()
  }

  /// Every one of `sprites`, in their order, where `changes` lay it: in the cells a change gives it, else where it was.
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

  /// Those of [`Self::new_list_from_ltx`] the packing tools act on, whose slots are [`EquipmentSlotClaim::Declared`].
  ///
  /// Placement alone is not enough where files are written: variants inherit the grid fields from the sections that own
  /// the art, and packing those would write art nobody authored.
  pub(crate) fn new_declared_list_from_ltx(ltx: &Ltx) -> Vec<Self> {
    let mut sprites: Vec<Self> = Self::new_list_from_ltx(ltx);

    sprites.retain(|sprite| sprite.claim == EquipmentSlotClaim::Declared);

    sprites
  }

  /// Describes the slot a section occupies, if it occupies one.
  ///
  /// Placement alone qualifies a section, and it is enough: in shipped configs no grid-complete section is an abstract
  /// base, as every one resolves a `class` or a `$spawn` somewhere in its chain. Resolved lookups see inherited fields,
  /// so an upgrade or `_nimble` variant reports at its base weapon's slot, which is where the engine draws it.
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

  /// The file this icon is stored as on its own, named for its section as spelled.
  ///
  /// # Errors
  ///
  /// Returns an error when the section name is not one host file name.
  pub(crate) fn to_host_file_name(&self, extension: XrayExtension) -> XrfResult<HostFileName> {
    Ok(HostFileName::new(&self.section, "Inventory icon section")?.with_extension(extension.as_str()))
  }
}
