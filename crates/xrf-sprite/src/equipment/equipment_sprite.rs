use serde::Serialize;
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostFileName;
use xrf_ltx::{Ltx, Section};
use xrf_vfs::{XrayAssetType, XrayLogicalPath};
use xrf_weapon::WeaponAddons;

use crate::equipment::{
  EquipmentGridRect, EquipmentItemKind, EquipmentSlotClaim, INVENTORY_ICON_GRID_SQUARE_BASE,
  LTX_FIELD_INVENTORY_ICON_PATH, LTX_FIELD_VISUAL,
};
use crate::sheet::SpriteRect;

/// A section that occupies part of an equipment sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSprite {
  pub section: String,
  pub claim: EquipmentSlotClaim,
  pub kind: EquipmentItemKind,
  /// The model the section lies in the world as, where it names one; whether a tree holds it is not looked up.
  pub visual: Option<XrayLogicalPath>,
  /// The addons a weapon takes; none for an item that is no weapon.
  pub addons: Option<WeaponAddons>,
  /// Where the section reads its icon from, when it overrides the default of `<section>.dds` beside the source.
  pub custom_icon: Option<String>,
  /// Engine identity of the config whose header declared the section, where the resolution stamped one.
  pub origin: Option<String>,
  pub x: u32,
  pub y: u32,
  pub w: u32,
  pub h: u32,
}

impl EquipmentSprite {
  /// Every section of a resolved config that occupies a slot, in the order the config declares them.
  pub fn new_list_from_ltx(ltx: &Ltx) -> Vec<Self> {
    ltx
      .iter()
      .filter_map(|(name, section)| Self::new_optional_from_section(ltx, (name, section)))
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
  /// Placement alone qualifies a section, and it is enough on every real tree: of the grid-complete sections in vanilla
  /// Call of Pripyat and in Anomaly, not one is an abstract base — every one resolves a `class` or a `$spawn` somewhere
  /// in its chain. Resolved lookups see inherited fields, so an upgrade or `_nimble` variant reports at its base
  /// weapon's slot, which is where the engine draws it. A weapon's scopes are sections of their own, read from `ltx`.
  pub(crate) fn new_optional_from_section(ltx: &Ltx, (name, section): (&str, &Section)) -> Option<Self> {
    let claim: EquipmentSlotClaim = EquipmentSlotClaim::of_section(section)?;
    let rect: EquipmentGridRect = EquipmentGridRect::new_optional_from_section(section)?;

    Some(Self {
      section: String::from(name),
      claim,
      kind: EquipmentItemKind::of_section(section),
      visual: section
        .get(LTX_FIELD_VISUAL)
        .map(str::trim)
        .filter(|visual| !visual.is_empty())
        .and_then(|visual| XrayAssetType::Ogf.get_rules()?.locate(visual).ok()),
      addons: WeaponAddons::read_declared(ltx, name),
      custom_icon: section.get(LTX_FIELD_INVENTORY_ICON_PATH).map(Into::into),
      origin: section.get_origin().map(Into::into),
      x: rect.x,
      y: rect.y,
      w: rect.w,
      h: rect.h,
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
