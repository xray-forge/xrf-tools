use xrf_game_alife::AlifeStatus;
use xrf_game_loop::LoopStepper;
use xrf_game_movement::MovementCamera;

use crate::state::game_state::GameState;
use crate::time::game_clock::GameClock;

/// Game status read from the state between two ticks instead of published every tick: tick, day, player camera and
/// A-Life counts, copied without walking, so the read is nearly free for the loop thread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameStatus {
  pub tick: u64,
  /// Game seconds since midnight.
  pub time_of_day: f32,
  /// Game seconds per real second.
  pub time_factor: f32,
  pub camera: MovementCamera,
  pub alife: AlifeStatus,
}

impl GameStatus {
  /// Reads the status of the state `stepper` holds.
  pub(crate) fn read(stepper: &LoopStepper<GameState>) -> Self {
    let state: &GameState = stepper.get_state();

    Self {
      tick: stepper.get_time().tick,
      time_of_day: state.progress.time.get_time_of_day(),
      time_factor: state.progress.time.get_clock().factor,
      camera: state
        .get_player_mover()
        .map(|mover| *mover.get_camera())
        .unwrap_or_default(),
      alife: state
        .world
        .stores
        .alife
        .get_status(&state.static_data.alife, &state.world.objects),
    }
  }

  /// Formats the time of day as `hh:mm`.
  pub(crate) fn format_time_of_day(&self) -> String {
    GameClock::format_time_of_day(self.time_of_day)
  }
}
