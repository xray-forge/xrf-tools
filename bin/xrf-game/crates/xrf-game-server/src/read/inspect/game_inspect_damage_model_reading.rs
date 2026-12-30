use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_health::ArmorBullets;
use xrf_game_objects::ObjectId;

use crate::read::inspect::game_inspect_armor_reading::GameInspectArmorReading;
use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_wound_reading::GameInspectWoundReading;

/// Damage model of an inspected creature, as agents read it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectDamageModelReading<'a> {
  /// Share of a hit's power taken from health.
  pub(crate) health_share: f32,
  /// Health above which a killing hit spares the creature; 0 for no last chance.
  pub(crate) killing_hit_threshold: f32,
  /// Health a spared creature is left at.
  pub(crate) last_chance_health: f32,
  /// Time a spared creature takes no damage, in seconds.
  pub(crate) invulnerable_time_s: f32,
  /// Last tick on which a spared creature takes no damage; null when not spared.
  pub(crate) spared_until_tick: Option<u64>,
  /// Id of the owner of the last hit, whom its death would name; null when not hit since it came online.
  pub(crate) last_attacker_id: Option<u64>,
  /// Health lost in a game second for each unit of bleeding.
  pub(crate) bleeding_rate: f32,
  /// Factor of the wounds' total size in bleeding.
  pub(crate) bleeding_factor: f32,
  /// Size each damage type of a wound heals in a game second.
  pub(crate) wound_healing_rate: f32,
  /// Size below which a damage type of a wound closes.
  pub(crate) min_wound_size: f32,
  /// Health regained in a game second.
  pub(crate) health_restore_rate: f32,
  /// Health the open wounds take in a game second.
  pub(crate) bleeding_per_game_s: f32,
  /// Open wounds, in the order they opened.
  pub(crate) wounds: Vec<GameInspectWoundReading<'a>>,
  /// Factor of a stalker's rank on every hit; null for a creature without rank.
  pub(crate) rank_factor: Option<f32>,
  /// Source of the immunities: `visual`, `creature`, or `difficulty` for a player whose game sets some of them.
  pub(crate) immunities_source: &'static str,
  /// Factor on the hits of each damage type, by its name.
  pub(crate) immunities: BTreeMap<&'a str, f32>,
  /// Multiplier of every hit after armour and immunity, by the difficulty; 1 for every creature but the player.
  pub(crate) damage_taken: f32,
  /// Armour of every bone that the visual's plates leave bare; null without a visual's armour.
  pub(crate) bone_armor_default: Option<f32>,
  /// Armour of each bone under a plate of the visual; null without a visual's armour.
  pub(crate) bone_armor: Option<BTreeMap<&'a str, f32>>,
  /// Share of its power a bullet stopped by the visual's armour keeps; null without one.
  pub(crate) bone_hit_fraction: Option<f32>,
  /// Factor on the piercing a bullet needs beyond the visual's armour to keep its power; null without one.
  pub(crate) bone_piercing_scale: Option<f32>,
  /// Armour it wears, in the order it weakens a hit.
  pub(crate) armors: Vec<GameInspectArmorReading<'a>>,
  /// Hide armour; null for a creature without a hide.
  pub(crate) skin_armor: Option<f32>,
  /// Share of its power a bullet stopped by the hide keeps; null without a hide.
  pub(crate) skin_hit_fraction: Option<f32>,
}

impl<'a> GameInspectDamageModelReading<'a> {
  /// Creates the reading of `model`.
  pub(crate) fn of(model: &'a GameInspectDamageModel) -> Self {
    let bullets: Option<&ArmorBullets> = model.visual_armor.as_ref().map(|armor| &armor.bullets);

    Self {
      health_share: model.condition.health_share,
      killing_hit_threshold: model.condition.killing_hit_threshold,
      last_chance_health: model.condition.last_chance_health,
      invulnerable_time_s: model.condition.invulnerable_time,
      spared_until_tick: model.spared_until,
      last_attacker_id: model.last_attacker.map(ObjectId::get_raw),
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
      immunities_source: GameInspectDamageModel::get_source_name(model.immunities_source),
      immunities: model
        .immunities
        .iter()
        .map(|(damage_type, factor)| (damage_type.as_str(), *factor))
        .collect(),
      damage_taken: model.damage_taken,
      bone_armor_default: bullets.map(|bullets| bullets.default_armor),
      bone_armor: bullets.map(|bullets| bullets.list_bones().collect()),
      bone_hit_fraction: bullets.map(|bullets| bullets.hit_fraction),
      bone_piercing_scale: bullets.map(|bullets| bullets.piercing_scale),
      armors: model.armors.iter().map(GameInspectArmorReading::of).collect(),
      skin_armor: model.skin.map(|skin| skin.armor),
      skin_hit_fraction: model.skin.map(|skin| skin.hit_fraction),
    }
  }
}
