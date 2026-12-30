use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_health::ArmorBullets;

use crate::read::inspect::game_inspect_armor::GameInspectArmor;

/// Outfit or helmet of an inspected creature, as agents read it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectArmorReading<'a> {
  /// Item id as `inspect` takes it.
  pub(crate) item: u64,
  /// `outfit` or `helmet`.
  pub(crate) kind: &'static str,
  /// Item entity.
  pub(crate) entity: &'a str,
  /// Condition of the item, which scales its protections and armour.
  pub(crate) condition: f32,
  /// Power taken off a hit of each damage type at full condition; a type left out loses nothing.
  pub(crate) protection: BTreeMap<&'a str, f32>,
  /// Share of its power a stopped bullet keeps.
  pub(crate) hit_fraction: f32,
  /// Piercing above the armour a bullet needs to keep its power.
  pub(crate) piercing_scale: f32,
  /// Margin and stopped factor of armour that weighs bullets by bands of piercing; null for other armour.
  pub(crate) piercing_bands: Option<[f32; 2]>,
  /// Armour of every bone without a plate.
  pub(crate) bone_armor_default: f32,
  /// Armour of each bone a plate covers.
  pub(crate) bone_armor: BTreeMap<&'a str, f32>,
  /// Condition lost to a hit of each damage type at power 1; a type left out wears nothing.
  pub(crate) wear: BTreeMap<&'a str, f32>,
}

impl<'a> GameInspectArmorReading<'a> {
  /// Creates the reading of `armor`.
  pub(crate) fn of(armor: &'a GameInspectArmor) -> Self {
    let bullets: &ArmorBullets = &armor.definition.bullets;

    Self {
      item: armor.item.get_raw(),
      kind: armor.get_kind(),
      entity: armor.entity.as_str(),
      condition: armor.condition,
      protection: armor
        .definition
        .protection
        .iter()
        .map(|(name, value)| (name, *value))
        .collect(),
      hit_fraction: bullets.hit_fraction,
      piercing_scale: bullets.piercing_scale,
      piercing_bands: bullets.piercing_bands.map(|bands| [bands.margin, bands.stopped_factor]),
      bone_armor_default: bullets.default_armor,
      bone_armor: bullets.list_bones().collect(),
      wear: armor
        .definition
        .wear
        .iter()
        .map(|(name, value)| (name, *value))
        .collect(),
    }
  }
}
