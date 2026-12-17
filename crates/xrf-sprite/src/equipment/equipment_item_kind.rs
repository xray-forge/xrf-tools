use serde::Serialize;
use xrf_ltx::Section;
use xrf_spawn::ClsId;

use crate::equipment::{LTX_FIELD_CLASS, LTX_FIELD_KIND};

/// What sort of item an inventory icon shows, as broadly as one look or one way of standing suits the sort.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EquipmentItemKind {
  Weapon,
  /// A scope, a silencer or a launcher, worn by a weapon.
  Addon,
  Ammo,
  Explosive,
  Outfit,
  Helmet,
  Artefact,
  Device,
  /// Food, drink and medicine.
  Consumable,
  /// Papers, keys, quest items and anything the others do not place.
  Other,
}

impl EquipmentItemKind {
  /// The kind a resolved section's own `kind` names, Anomaly's, or else the one its engine `class` is of.
  pub(crate) fn of_section(section: &Section) -> Self {
    section
      .get(LTX_FIELD_KIND)
      .and_then(|kind| Self::of_kind(kind.trim()))
      .or_else(|| {
        section
          .get(LTX_FIELD_CLASS)
          .and_then(|class| Self::of_class(class.trim()))
      })
      .unwrap_or(Self::Other)
  }

  fn of_kind(kind: &str) -> Option<Self> {
    match kind {
      "w_ammo" => Some(Self::Ammo),
      "w_explosive" => Some(Self::Explosive),
      "o_helmet" => Some(Self::Helmet),
      "i_arty" | "i_arty_junk" | "i_arty_cont" => Some(Self::Artefact),
      "i_food" | "i_drink" | "i_medical" | "i_mutant_raw" | "i_mutant_cooked" => Some(Self::Consumable),
      "i_device" => Some(Self::Device),
      kind if kind.starts_with("w_") => Some(Self::Weapon),
      kind if kind.starts_with("o_") => Some(Self::Outfit),
      _ => None,
    }
  }

  /// By the class a spawned object is created as, or as a weapon by the start every weapon's class shares: games and
  /// mods have weapons no class of [`ClsId`] is read from.
  fn of_class(class: &str) -> Option<Self> {
    match ClsId::from_class_name(class) {
      Some(ClsId::WpGLaun | ClsId::WpScope | ClsId::WpSilen) => Some(Self::Addon),
      Some(ClsId::AmmoS | ClsId::SM209 | ClsId::SOG7B | ClsId::SVog25) => Some(Self::Ammo),
      Some(ClsId::GF1S | ClsId::GFake | ClsId::GRgd5S | ClsId::GRpg7 | ClsId::SExplo) => Some(Self::Explosive),
      Some(ClsId::EStlk) => Some(Self::Outfit),
      Some(ClsId::EHlmet) => Some(Self::Helmet),
      Some(ClsId::Artefact | ClsId::ScrptArt) => Some(Self::Artefact),
      Some(
        ClsId::DFlare
        | ClsId::DPda
        | ClsId::DetAdva
        | ClsId::DetElit
        | ClsId::DetScie
        | ClsId::DetSimp
        | ClsId::SPda
        | ClsId::TorchS,
      ) => Some(Self::Device),
      Some(ClsId::SFood) => Some(Self::Consumable),
      _ if class.starts_with("W_") || class.starts_with("WP_") => Some(Self::Weapon),
      _ => None,
    }
  }
}
