use xrf_game_ballistics::{BlastTarget, Explosion};
use xrf_game_collision::CreatureShape;
use xrf_game_objects::ObjectRegistry;
use xrf_physics::PhysicsWorld;

use crate::state::game_explode_command::GameExplodeCommand;
use crate::state::game_explosion_error::GameExplosionError;
use crate::state::game_state::GameState;

impl GameState {
  /// Queues the explosion of `command` for the next tick.
  ///
  /// # Errors
  ///
  /// Returns an error for an entity that does not explode and for a position outside the physics world's frame.
  pub(crate) fn explode(&mut self, command: GameExplodeCommand) -> Result<(), GameExplosionError> {
    let GameExplodeCommand { entity, position } = command;

    if self.static_data.explosions.get(&entity).is_none() {
      return Err(GameExplosionError::NoExplosion { entity });
    }

    if !PhysicsWorld::is_in_frame(position) {
      return Err(GameExplosionError::OutsidePhysics { position });
    }

    self.world.stores.explosions.push(Explosion {
      entity,
      position,
      owner: self.world.player,
    });

    Ok(())
  }

  /// Returns the bodies a blast wave may reach, creatures before projectiles and each in id order; empty when no
  /// explosion is queued.
  ///
  /// These are the living online creatures in the standing shape of their entity, everyone lying, the dead included, no
  /// higher than their width, and the projectiles that a blast can set off.
  pub(crate) fn find_blast_targets(&self) -> Vec<BlastTarget> {
    let objects: &ObjectRegistry = &self.world.objects;

    if self.world.stores.explosions.is_empty() {
      return Vec::new();
    }

    self
      .world
      .stores
      .movers
      .iter()
      .map(|(id, _)| (id, self.is_fallen(id)))
      .filter(|(id, is_fallen)| *is_fallen || objects.is_alive(*id))
      .filter_map(|(id, is_fallen)| {
        let shape: &CreatureShape = self
          .static_data
          .creature_shapes
          .find(&objects.get_records().get(id)?.entity)?;

        Some(BlastTarget {
          object: id,
          feet: objects.get_place(id)?.position,
          height: if is_fallen { 2.0 * shape.radius } else { shape.height },
          radius: shape.radius,
        })
      })
      .chain(self.find_projectile_blast_targets())
      .collect()
  }
}
