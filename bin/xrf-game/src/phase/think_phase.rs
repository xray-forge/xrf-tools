use xrf_game_loop::LoopTime;
use xrf_game_weapons::WeaponIntent;

use crate::creature::attack_controller::AttackController;
use crate::state::game_state::GameState;

/// The think phase as the writer of its channels: only its step holds one, so no other phase writes them.
#[derive(Debug)]
pub struct ThinkPhase {
  _private: (),
}

impl GameState {
  /// Creatures' controllers decide what they ask this tick: each creature told to attack aims and pulls its trigger.
  pub(crate) fn step_think(&mut self, time: &LoopTime) {
    xrf_profiler::scope!("think");

    let phase: ThinkPhase = ThinkPhase { _private: () };
    let intents: Vec<WeaponIntent> = AttackController::think(
      (&self.world.stores.attacks, &self.world.objects, &self.inventory),
      time.tick,
    );

    self.channels.intents.write(&phase).extend(intents);
  }
}
