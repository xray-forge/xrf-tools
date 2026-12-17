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
use crate::hooks::health_hooks::HealthHooks;
use crate::state::health_stores::HealthStores;

/// What a health step reads and writes: the sections' and visuals' configs, the creatures' spans and wounds, the
/// attributes the game knows and each creature's row of them, whose modifiers change its immunities and rates and whose
/// radiation hits raise and time lowers, the tick's hits and instant changes to health and wounds, the registry whose
/// creature rows hold health and whose item rows hold worn armour's condition, what each creature wears, the hooks,
/// where what each hit did and each death go, the game's random streams sizing the wounds, and the game time the tick
/// covers, which wounds bleed and close over.
pub struct HealthContext<'a> {
  pub configs: &'a HealthConfigs,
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
