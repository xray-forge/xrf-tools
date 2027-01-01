use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_health::ArmorBullets;

use crate::read::inspect::game_inspect_armor::GameInspectArmor;
use crate::read::inspect::game_inspect_piercing_bands_reading::GameInspectPiercingBandsReading;

/// Armour that an inspected creature wears, as agents read it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectArmorReading<'a> {
  /// Item id as `inspect` takes it.
  pub(crate) item: u64,
  /// Slot it is worn in.
  pub(crate) slot: &'a str,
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
  /// Bands of piercing of armour that weighs bullets by them; null for other armour.
  pub(crate) piercing_bands: Option<GameInspectPiercingBandsReading>,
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
    let bullets: &ArmorBullets = &armor.bullets;

    Self {
      item: armor.item.get_raw(),
      slot: &armor.slot,
      entity: armor.entity.as_str(),
      condition: armor.condition,
      protection: armor
        .protection
        .iter()
        .map(|(name, value)| (name.as_str(), *value))
        .collect(),
      hit_fraction: bullets.hit_fraction,
      piercing_scale: bullets.piercing_scale,
      piercing_bands: bullets.piercing_bands.as_ref().map(GameInspectPiercingBandsReading::of),
      bone_armor_default: bullets.default_armor,
      bone_armor: bullets.list_bones().collect(),
      wear: armor.wear.iter().map(|(name, value)| (name.as_str(), *value)).collect(),
    }
  }
}
