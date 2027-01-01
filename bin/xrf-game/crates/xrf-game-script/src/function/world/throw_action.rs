use xrf_game_ballistics::Projectile;
use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_movement::{MovementCamera, Mover};
use xrf_game_objects::{EntityName, ObjectId, ObjectPlace};
use xrf_math::glam::Vec3;

use crate::api::game_object_api::GameObjectApi;
use crate::api::projectile_spawner::ProjectileSpawner;
use crate::api::script_context::ScriptContext;
use crate::api::spawn_error::SpawnError;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;

/// Throws a new grenade, rocket or other projectile from the player's eye along the view. It flies until its fuse ends
/// it, and explodes if its entity does.
#[derive(Clone, Debug, Definition)]
pub struct ThrowAction {
  /// Entity that flies.
  pub projectile: DefinitionReference<EntityKind>,
  /// Speed along the view, to which the player's own is added.
  #[field(default = 20.0, min = 0, max = 200, unit = "metres a second")]
  pub speed: f32,
}

impl GameAction for ThrowAction {
  const NAME: &'static str = "throw";

  type Subject = ();

  fn get_requirement(&self) -> Option<GameActionRequirement> {
    Some(GameActionRequirement::Projectile(EntityName::new(
      self.projectile.get_name(),
    )))
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    let ScriptContext {
      objects,
      player,
      movement,
      combat,
      inventory,
      tick,
      effective_tick,
      ..
    } = &mut api.context;
    let owner: ObjectId = *player;
    let eye: MovementCamera = *movement
      .character_bodies
      .get(owner)
      .ok_or(SpawnError::NoPlayer)?
      .get_camera();
    let standing: ObjectPlace = objects.get_place(owner).ok_or(SpawnError::NoPlayer)?;
    let forward: Vec3 = eye.get_forward().normalize_or(Vec3::Z);
    let carried: Vec3 = movement.movers.get(owner).map_or(Vec3::ZERO, Mover::get_velocity);

    ProjectileSpawner {
      definitions: combat.projectile_definitions,
      items: inventory.items,
      projectiles: &mut *combat.projectiles,
      tick: *tick,
    }
    .spawn(
      objects,
      &EntityName::new(self.projectile.get_name()),
      ObjectPlace {
        position: eye.position,
        direction: ObjectPlace::get_facing(forward),
        ..standing
      },
      Projectile::new(owner, forward * self.speed + carried, *effective_tick),
    )?;

    Ok(())
  }
}
