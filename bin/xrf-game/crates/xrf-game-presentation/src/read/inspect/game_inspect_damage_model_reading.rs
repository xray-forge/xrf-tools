use std::collections::BTreeMap;

use serde::Serialize;

use crate::read::inspect::game_inspect_armor_reading::GameInspectArmorReading;
use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_wound_reading::GameInspectWoundReading;

/// What weighs an inspected creature's hits, the armour it wears and the wounds it bleeds by, as agents read it. A view
/// because the health crate has no serde and keeps durations and bone armour in its own types.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectDamageModelReading<'a> {
  /// Share of a hit's power taken from health (`health_hit_part`).
  pub(crate) health_hit_part: f32,
  /// Health above which a killing hit spares the creature; 0 for no last chance.
  pub(crate) killing_hit_threshold: f32,
  /// Health a spared creature is left at.
  pub(crate) last_chance_health: f32,
  /// How long a spared creature takes no harm, in seconds.
  pub(crate) invulnerable_time_s: f32,
  /// Last tick a spared creature takes no harm until; null when not spared.
  pub(crate) spared_until_tick: Option<u64>,
  /// Health lost a game second for each unit its wounds bleed by (`bleeding_v`).
  pub(crate) bleeding_rate: f32,
  /// What its wounds' sizes together are taken by to bleed (`bleed_speed_k`).
  pub(crate) bleeding_factor: f32,
  /// Size each kind of a wound closes by a game second (`wound_incarnation_v`).
  pub(crate) wound_healing_rate: f32,
  /// Size below which a kind of a wound closes whole (`min_wound_size`).
  pub(crate) min_wound_size: f32,
  /// Health regained a game second (`health_restore_v`).
  pub(crate) health_restore_rate: f32,
  /// Health its open wounds take a game second now.
  pub(crate) bleeding_per_game_s: f32,
  /// Open wounds, in the order they opened.
  pub(crate) wounds: Vec<GameInspectWoundReading<'a>>,
  /// Factor a stalker's rank takes every hit by; null for a creature rank does not weigh.
  pub(crate) rank_factor: Option<f32>,
  /// Where the immunities come from: `visual` or `section`.
  pub(crate) immunities_source: &'static str,
  /// Factor each hit kind is taken by, keyed by its config key.
  pub(crate) immunities: BTreeMap<&'static str, f32>,
  /// Bone armour every unnamed bone takes; null without a visual's bone protection.
  pub(crate) bone_armor_default: Option<f32>,
  /// Armour of each bone the protection names, in lower case; null without one.
  pub(crate) bone_armor: Option<BTreeMap<&'a str, f32>>,
  /// Share of its power a bullet the bone armour stops keeps (`hit_fraction_npc`); null without one.
  pub(crate) bone_hit_fraction: Option<f32>,
  /// Piercing past the armour a bullet needs to keep its power (`ap_scale`); null without one.
  pub(crate) bone_ap_scale: Option<f32>,
  /// The outfit, then the helmet, it wears.
  pub(crate) armors: Vec<GameInspectArmorReading<'a>>,
  /// Hide armour (`skin_armor`); null for a creature without a hide.
  pub(crate) skin_armor: Option<f32>,
  /// Share of its power a bullet the hide stops keeps (`hit_fraction_monster`); null without a hide.
  pub(crate) skin_hit_fraction: Option<f32>,
}

impl<'a> GameInspectDamageModelReading<'a> {
  /// Creates the reading of `model`.
  pub(crate) fn of(model: &'a GameInspectDamageModel) -> Self {
    Self {
      health_hit_part: model.condition.health_hit_part,
      killing_hit_threshold: model.condition.killing_hit_threshold,
      last_chance_health: model.condition.last_chance_health,
      invulnerable_time_s: model.condition.invulnerable_time.as_secs_f32(),
      spared_until_tick: model.spared_until,
      bleeding_rate: model.condition.bleeding_rate,
      bleeding_factor: model.condition.bleeding_factor,
      wound_healing_rate: model.condition.wound_healing_rate,
      min_wound_size: model.condition.min_wound_size,
      health_restore_rate: model.condition.health_restore_rate,
      bleeding_per_game_s: model.get_bleeding(),
      wounds: model
        .wounds
        .get_wounds()
        .iter()
        .map(GameInspectWoundReading::of)
        .collect(),
      rank_factor: model.rank_factor,
      immunities_source: if model.is_visual_immunities {
        "visual"
      } else {
        "section"
      },
      immunities: model.immunities.get_factors().into_iter().collect(),
      bone_armor_default: model
        .protections
        .as_ref()
        .map(|protections| protections.get_default_armor()),
      bone_armor: model
        .protections
        .as_ref()
        .map(|protections| protections.get_armors().into_iter().collect()),
      bone_hit_fraction: model.protections.as_ref().map(|protections| protections.hit_fraction),
      bone_ap_scale: model.protections.as_ref().map(|protections| protections.ap_scale),
      armors: model.armors.iter().map(GameInspectArmorReading::of).collect(),
      skin_armor: model.skin.map(|skin| skin.armor),
      skin_hit_fraction: model.skin.map(|skin| skin.hit_fraction),
    }
  }
}
