use xrf_game_contract::{CreatureRequests, MovementHeading};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::state::game_knockdown_command::GameKnockdownCommand;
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
    let id: ObjectId = self.find_moved(creature)?;
    let change: Vec3 = self.find_throw(id, forward, up);

    if let Some(mut mover) = self.world.stores.movers.get_mut(id, self.progress.time.get_tick()) {
      mover.launch(change);
    }

    Ok(())
  }

  /// Has the creature `command` names fall limp at the next tick, thrown as it asks along where it faces now.
  ///
  /// # Errors
  ///
  /// Refuses an object nothing moves, as one offline or no creature.
  pub(crate) fn knock_down(&mut self, command: GameKnockdownCommand) -> Result<(), GameLaunchError> {
    let GameKnockdownCommand { creature, forward, up } = command;
    let id: ObjectId = self.find_moved(creature)?;
    let change: Vec3 = self.find_throw(id, forward, up);

    self.ask(id, |requests| requests.knockdown = Some(change));

    Ok(())
  }

  /// Has creature `creature`, by raw id, stagger at the next tick.
  ///
  /// # Errors
  ///
  /// Refuses an object nothing moves, as one offline or no creature, and one hits never stagger.
  pub(crate) fn stagger(&mut self, creature: u64) -> Result<(), GameLaunchError> {
    let id: ObjectId = self.find_moved(creature)?;

    self
      .world
      .objects
      .get_records()
      .get(id)
      .and_then(|record| self.static_data.staggers.find_threshold(&record.section))
      .ok_or(GameLaunchError::NeverStaggers { creature })?;

    self.ask(id, |requests| requests.stagger = true);

    Ok(())
  }

  /// Returns the creature of raw id `creature`, which has a mover.
  fn find_moved(&self, creature: u64) -> Result<ObjectId, GameLaunchError> {
    ObjectId::of_raw(creature)
      .filter(|id| self.world.stores.movers.contains(*id))
      .ok_or(GameLaunchError::NoMover { creature })
  }

  /// Returns the change of velocity that throws creature `id` at `forward` m/s along where it faces and `up`.
  fn find_throw(&self, id: ObjectId, forward: f32, up: f32) -> Vec3 {
    let GameStores {
      intents,
      character_bodies,
      ..
    } = &self.world.stores;
    let heading: MovementHeading =
      Self::find_heading(intents.get(id), character_bodies.get(id), &self.world.objects, id);
    let (sin, cos): (f32, f32) = heading.yaw.sin_cos();

    Vec3::new(sin * forward, up, cos * forward)
  }

  fn ask(&mut self, id: ObjectId, ask: impl FnOnce(&mut CreatureRequests)) {
    let tick: u64 = self.progress.time.get_tick();

    ask(&mut self.world.stores.requests.get_mut_or_default(id, tick));
  }
}
