use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_ballistics::{Explosion, ExplosionDefinitions, Projectile, ProjectileDefinitions};
use xrf_game_behaviour::{AttackOrder, CreatureAttackDefinition, CreatureStaggerDefinition};
use xrf_game_body::CreatureBodies;
use xrf_game_contract::DamageTypes;
use xrf_game_death::Corpses;
use xrf_game_health::{HealthConfigs, HealthStores};
use xrf_game_objects::EntityName;
use xrf_game_weapons::WeaponHolder;
use xrf_game_world::{Online, Store};

/// Parts of the game lent to scripts for its fights: hits, explosions, projectiles and attacks.
pub struct ScriptCombatContext<'w> {
  pub damage_types: &'w DamageTypes,
  /// Health settings of creatures, by entity; one without them takes no hits.
  pub health_configs: &'w HealthConfigs,
  /// Bodies of creatures, whose bones a hit may name.
  pub bodies: &'w CreatureBodies,
  /// Condition of creatures. One taken to no health outside a hit joins `killed` with the tick, and the next health
  /// step reports its death.
  pub health: &'w mut HealthStores,
  /// Bodies of dead stalkers that wait for their release.
  pub corpses: &'w mut Corpses,
  /// Stagger settings of creatures, by entity.
  pub staggers: &'w BTreeMap<EntityName, Arc<CreatureStaggerDefinition>>,
  pub explosion_definitions: &'w ExplosionDefinitions,
  /// Explosions to go off in the next ballistics step.
  pub explosions: &'w mut Vec<Explosion>,
  pub projectile_definitions: &'w ProjectileDefinitions,
  pub projectiles: &'w mut Store<Projectile, Online>,
  pub attacks: &'w mut Store<AttackOrder, Online>,
  /// Body attacks of monsters, by entity.
  pub monster_attacks: &'w BTreeMap<EntityName, Arc<CreatureAttackDefinition>>,
  pub weapon_holders: &'w mut Store<WeaponHolder, Online>,
}
