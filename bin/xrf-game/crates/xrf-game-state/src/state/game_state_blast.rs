use xrf_game_ballistics::{Blast, BlastTarget};
use xrf_game_collision::CreatureShape;
use xrf_game_objects::ObjectRegistry;
use xrf_physics::PhysicsWorld;

use crate::state::game_blast_command::GameBlastCommand;
use crate::state::game_blast_error::GameBlastError;
use crate::state::game_state::GameState;

impl GameState {
  /// Queues the blast of `command` for the next tick.
  ///
  /// # Errors
  ///
  /// Returns an error for a section that does not explode and for a position outside the physics world's frame.
  pub(crate) fn blast(&mut self, command: GameBlastCommand) -> Result<(), GameBlastError> {
    let GameBlastCommand { section, position } = command;

    if self.static_data.blasts.get(&section).is_none() {
      return Err(GameBlastError::NoBlast { section });
    }

    if !PhysicsWorld::is_in_frame(position) {
      return Err(GameBlastError::OutsidePhysics { position });
    }

    self.world.stores.blasts.push(Blast {
      section,
      position,
      owner: self.world.player,
    });

    Ok(())
  }

  /// Returns the bodies a blast may reach, in id order; empty when no blast is queued.
  ///
  /// These are the living online creatures in the standing shape of their section, and everyone lying, the dead
  /// included, no higher than their width.
  pub(crate) fn find_blast_targets(&self) -> Vec<BlastTarget> {
    let objects: &ObjectRegistry = &self.world.objects;

    if self.world.stores.blasts.is_empty() {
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
          .find(&objects.get_records().get(id)?.section)?;

        Some(BlastTarget {
          object: id,
          feet: objects.get_place(id)?.position,
          height: if is_fallen { 2.0 * shape.radius } else { shape.height },
          radius: shape.radius,
        })
      })
      .collect()
  }
}
