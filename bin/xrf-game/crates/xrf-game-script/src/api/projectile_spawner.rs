use xrf_game_ballistics::{Projectile, ProjectileDefinition, ProjectileDefinitions};
use xrf_game_inventory::ItemDefinitions;
use xrf_game_objects::{EntityName, ObjectId, ObjectPlace, ObjectRegistry, ObjectVisual};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;

use crate::api::spawn_error::SpawnError;

/// Creation of the projectiles that actions throw and weapons launch.
pub struct ProjectileSpawner<'a> {
  pub definitions: &'a ProjectileDefinitions,
  /// Items, whose visual a projectile without its own is drawn in.
  pub items: &'a ItemDefinitions,
  pub projectiles: &'a mut Store<Projectile, Online>,
  pub tick: u64,
}

impl ProjectileSpawner<'_> {
  /// Creates an object of `entity` online at `place` that flies as `projectile`.
  ///
  /// It is an object like any other, so it has an id, is drawn and is saved, but exists only while its level is played.
  /// It is drawn as the entity's projectile says, or as its item looks. One that points along its flight is turned to
  /// it.
  ///
  /// # Errors
  ///
  /// Returns an error for an entity that is no projectile and when no id is free, creating nothing.
  pub fn spawn(
    &mut self,
    objects: &mut ObjectRegistry,
    entity: &EntityName,
    place: ObjectPlace,
    projectile: Projectile,
  ) -> Result<ObjectId, SpawnError> {
    let definition: &ProjectileDefinition = self
      .definitions
      .get(entity)
      .ok_or_else(|| SpawnError::NotProjectile { entity: entity.clone() })?;
    let direction: Vec3 = if definition.is_facing_flight && projectile.velocity != Vec3::ZERO {
      ObjectPlace::get_pitched_facing(projectile.velocity)
    } else {
      place.direction
    };
    let id: ObjectId = objects
      .create_in_level(entity, ObjectPlace { direction, ..place })
      .ok_or(SpawnError::NoFreeId)?;

    self.items.fill_made(objects, id);

    if let Some(visual) = definition.visual.as_deref().and_then(ObjectVisual::of_name) {
      objects.set_visual(id, visual);
    }

    objects.bring_online(id, self.tick);
    self.projectiles.insert(id, projectile, self.tick);

    Ok(id)
  }
}
