use xrf_game_ballistics::{Blast, BlastTarget};
use xrf_game_collision::CreatureShape;
use xrf_game_objects::ObjectRegistry;
use xrf_physics::PhysicsWorld;

use crate::state::game_blast_command::GameBlastCommand;
use crate::state::game_blast_error::GameBlastError;
use crate::state::game_state::GameState;

impl GameState {
  /// Sets the blast `command` asks for to go off at the next tick.
  ///
  /// # Errors
  ///
  /// Refuses a section that does not explode and a place outside the physics world's frame.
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

  /// Returns the living bodies a blast may reach, in id order: every online creature's, as its section's form stands;
  /// none while no blast waits.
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
      .filter(|(id, _)| objects.is_alive(*id))
      .filter_map(|(id, _)| {
        let shape: &CreatureShape = self
          .static_data
          .creature_shapes
          .find(&objects.get_records().get(id)?.section)?;

        Some(BlastTarget {
          object: id,
          feet: objects.get_place(id)?.position,
          height: shape.height,
          radius: shape.radius,
        })
      })
      .collect()
  }
}
