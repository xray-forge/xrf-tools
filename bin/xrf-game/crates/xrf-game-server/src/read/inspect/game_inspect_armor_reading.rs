use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_health::ArmorBullets;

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
  /// Taken off each hit kind's power at whole condition.
  pub(crate) protection: BTreeMap<&'static str, f32>,
  /// Share of its power a bullet the armour stops keeps.
  pub(crate) hit_fraction: f32,
  /// Piercing past the armour a bullet needs to keep its power.
  pub(crate) piercing_scale: f32,
  /// The margin and the stopped factor bullets are weighed by bands of piercing with; null where they are not.
  pub(crate) piercing_bands: Option<[f32; 2]>,
  /// Bone armour every bone without a plate takes.
  pub(crate) bone_armor_default: f32,
  /// Armour of each bone a plate covers.
  pub(crate) bone_armor: BTreeMap<&'a str, f32>,
  /// What a hit of each kind and power 1 wears its condition by.
  pub(crate) wear: BTreeMap<&'static str, f32>,
}

impl<'a> GameInspectArmorReading<'a> {
  /// Creates the reading of `armor`.
  pub(crate) fn of(armor: &'a GameInspectArmor) -> Self {
    let bullets: &ArmorBullets = &armor.definition.bullets;

    Self {
      item: armor.item.get_raw(),
      kind: armor.get_kind(),
      section: &armor.section,
      condition: armor.condition,
      protection: armor.definition.protection.list().into_iter().collect(),
      hit_fraction: bullets.hit_fraction,
      piercing_scale: bullets.piercing_scale,
      piercing_bands: bullets.piercing_bands.map(|bands| [bands.margin, bands.stopped_factor]),
      bone_armor_default: bullets.default_armor,
      bone_armor: bullets.list_bones().collect(),
      wear: armor.definition.wear.list().into_iter().collect(),
    }
  }
}
