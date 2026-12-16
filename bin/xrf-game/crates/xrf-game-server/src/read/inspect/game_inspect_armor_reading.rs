use std::collections::BTreeMap;

use serde::Serialize;
use xrf_game_contract::HitKind;

use crate::read::inspect::game_inspect_armor::GameInspectArmor;

/// An outfit or helmet an inspected creature wears, as agents read it. A view because the health crate has no serde.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectArmorReading<'a> {
  /// Item id as `inspect` takes it.
  pub(crate) item: u64,
  /// `outfit` or `helmet`.
  pub(crate) kind: &'static str,
  /// Item section.
  pub(crate) section: &'a str,
  /// Item condition, which weighs its protections and armour.
  pub(crate) condition: f32,
  /// Whether its condition wears (`use_condition`).
  pub(crate) uses_condition: bool,
  /// Taken off each hit kind's power at whole condition, keyed by its protection key.
  pub(crate) protections: BTreeMap<&'static str, f32>,
  /// Share of its power a bullet the armour stops keeps (`hit_fraction_actor`).
  pub(crate) hit_fraction: f32,
  /// Piercing past the armour a bullet needs to keep its power (`ap_scale`).
  pub(crate) ap_scale: f32,
  /// The other bullet formula's numbers (`fire_wound_param_1`, `fire_wound_param_2`); null without both.
  pub(crate) fire_wound_params: Option<[f32; 2]>,
  /// Bone armour every unnamed bone takes.
  pub(crate) bone_armor_default: f32,
  /// Armour of each bone the section names, in lower case.
  pub(crate) bone_armor: BTreeMap<&'a str, f32>,
  /// What each hit kind wears its condition by, keyed by its config key.
  pub(crate) wear_immunities: BTreeMap<&'static str, f32>,
}

impl<'a> GameInspectArmorReading<'a> {
  /// Creates the reading of `armor`.
  pub(crate) fn of(armor: &'a GameInspectArmor) -> Self {
    Self {
      item: armor.item.get_raw(),
      kind: armor.get_kind(),
      section: &armor.section,
      condition: armor.condition,
      uses_condition: armor.config.uses_condition,
      protections: HitKind::ALL
        .into_iter()
        .filter_map(|kind| Some((kind.get_protection_key()?, armor.config.get_protection(kind))))
        .collect(),
      hit_fraction: armor.config.hit_fraction,
      ap_scale: armor.config.bones.ap_scale,
      fire_wound_params: armor.config.fire_wound_params.map(|(first, second)| [first, second]),
      bone_armor_default: armor.config.bones.get_default_armor(),
      bone_armor: armor.config.bones.get_armors().into_iter().collect(),
      wear_immunities: armor.config.immunities.get_factors().into_iter().collect(),
    }
  }
}
