use serde::Serialize;
use xrf_ltx::Section;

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

  /// By the engine's and the scripts' spellings alike, whose weapons all start `W_` or `WP_`.
  fn of_class(class: &str) -> Option<Self> {
    match class {
      "W_SCOPE" | "W_SILENC" | "W_GLAUNC" | "WP_SCOPE" | "WP_SILEN" | "WP_GLAUN" => Some(Self::Addon),
      "AMMO" | "AMMO_S" | "A_VOG25" | "A_OG7B" | "A_M209" | "S_VOG25" | "S_OG7B" | "S_M209" => Some(Self::Ammo),
      "ARTEFACT" | "SCRPTART" => Some(Self::Artefact),
      "E_HLMET" => Some(Self::Helmet),
      "E_STLK" => Some(Self::Outfit),
      "II_FOOD" | "S_FOOD" | "II_BOTTL" | "II_MEDKI" | "S_MEDKI" | "II_BANDG" | "II_ANTIR" => Some(Self::Consumable),
      "D_TORCH" | "TORCH_S" | "D_FLARE" | "D_SIMDET" | "D_ADVANC" | "D_ELITE" | "D_PDA" => Some(Self::Device),
      "S_EXPLO" | "II_EXPLO" => Some(Self::Explosive),
      class if class.starts_with("DET_") => Some(Self::Device),
      class if class.starts_with("EQU_") => Some(Self::Outfit),
      class if class.starts_with("G_") => Some(Self::Explosive),
      class if class.starts_with("W_") || class.starts_with("WP_") => Some(Self::Weapon),
      _ => None,
    }
  }
}
