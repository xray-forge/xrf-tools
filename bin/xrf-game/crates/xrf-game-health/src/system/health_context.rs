use std::time::Duration;

use xrf_game_attributes::{AttributeRegistry, CreatureAttributeChange, CreatureAttributes};
use xrf_game_contract::Hit;
use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, RandomStreams, Store};

use crate::config::creature_visual_configs::CreatureVisualConfigs;
use crate::config::health_configs::HealthConfigs;
use crate::equipment::creature_equipment::CreatureEquipment;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_death::CreatureDeath;
use crate::hit::health_overrides::HealthOverrides;
use crate::hooks::health_hooks::HealthHooks;
use crate::state::health_stores::HealthStores;

/// Data that a health step reads and writes, with the game time it covers.
pub struct HealthContext<'a> {
  pub configs: &'a HealthConfigs,
  /// Values that one creature, such as the player, takes its hits by in place of its own.
  pub overrides: Option<HealthOverrides<'a>>,
  pub visuals: &'a CreatureVisualConfigs,
  pub stores: &'a mut HealthStores,
  pub registry: &'a AttributeRegistry,
  pub attributes: &'a mut Store<CreatureAttributes, Online>,
  pub hits: &'a [Hit],
  pub changes: &'a [CreatureAttributeChange],
  pub objects: &'a mut ObjectRegistry,
  pub equipment: &'a dyn CreatureEquipment,
  pub hooks: &'a HealthHooks,
  pub damages: &'a mut Vec<CreatureDamage>,
  pub deaths: &'a mut Vec<CreatureDeath>,
  pub random: &'a mut RandomStreams,
  pub game_step: Duration,
}
