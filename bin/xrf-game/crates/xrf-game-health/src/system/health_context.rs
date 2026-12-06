use std::time::Duration;

use xrf_game_hooks::HookRegistry;
use xrf_game_objects::ObjectRegistry;
use xrf_game_world::RandomStreams;

use crate::equipment::creature_equipment::CreatureEquipment;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_hit::CreatureHit;

/// What a health step reads and writes: the tick's hits, the registry whose creature rows hold health and whose item
/// rows hold worn armour's condition, what each creature wears, the hooks, where what each hit did goes, the game's
/// random streams sizing the wounds, and the game time the tick covers, which wounds bleed and close over.
pub struct HealthContext<'a> {
  pub hits: &'a [CreatureHit],
  pub objects: &'a mut ObjectRegistry,
  pub equipment: &'a dyn CreatureEquipment,
  pub hooks: &'a HookRegistry,
  pub damages: &'a mut Vec<CreatureDamage>,
  pub random: &'a mut RandomStreams,
  pub game_step: Duration,
}
