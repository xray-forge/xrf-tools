use xrf_game_contract::MovementHeading;
use xrf_game_movement::Mover;
use xrf_game_objects::ObjectId;
use xrf_game_world::RowMut;
use xrf_math::glam::Vec3;

use crate::state::game_launch_command::GameLaunchCommand;
use crate::state::game_launch_error::GameLaunchError;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Launches the creature `command` names as it asks, along where it faces now; it moves so from the next tick.
  ///
  /// # Errors
  ///
  /// Refuses an object nothing moves, as one offline or no creature.
  pub(crate) fn launch(&mut self, command: GameLaunchCommand) -> Result<(), GameLaunchError> {
    let GameLaunchCommand { creature, forward, up } = command;
    let refusal: GameLaunchError = GameLaunchError::NoMover { creature };
    let id: ObjectId = ObjectId::of_raw(creature).ok_or(refusal.clone())?;
    let GameStores {
      movers,
      intents,
      character_bodies,
      ..
    } = &mut self.world.stores;
    let heading: MovementHeading =
      Self::find_heading(intents.get(id), character_bodies.get(id), &self.world.objects, id);
    let mut mover: RowMut<'_, Mover> = movers.get_mut(id, self.progress.time.get_tick()).ok_or(refusal)?;
    let (sin, cos): (f32, f32) = heading.yaw.sin_cos();

    mover.launch(Vec3::new(sin * forward, up, cos * forward));

    Ok(())
  }
}
