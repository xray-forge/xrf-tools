use xrf_game_hooks::HookRegistry;
use xrf_game_objects::ObjectRegistry;

use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_hit::CreatureHit;

/// What a health step reads and writes: the tick's hits, the registry whose creature rows hold health, the hooks, and
/// where what each hit took goes.
pub struct HealthContext<'a> {
  pub hits: &'a [CreatureHit],
  pub objects: &'a mut ObjectRegistry,
  pub hooks: &'a HookRegistry,
  pub damages: &'a mut Vec<CreatureDamage>,
}
