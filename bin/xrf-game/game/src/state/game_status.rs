use xrf_game_alife::AlifeStatus;
use xrf_game_loop::LoopStepper;
use xrf_game_movement::MovementCamera;

use crate::state::game_state::GameState;

/// Where the game stands, read from the state between two of the loop's ticks rather than published every tick: the
/// tick, the day, the player's camera and A-Life's counts, copied and never walked, so the read costs the loop's thread
/// next to nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameStatus {
  pub tick: u64,
  /// Game seconds since midnight.
  pub time_of_day: f32,
  /// Game seconds a real second.
  pub time_factor: f32,
  pub camera: MovementCamera,
  pub alife: AlifeStatus,
}

impl GameStatus {
  /// The status of the state `stepper` holds.
  pub(crate) fn read(stepper: &LoopStepper<GameState>) -> Self {
    let state: &GameState = stepper.get_state();

    Self {
      tick: stepper.get_time().tick,
      time_of_day: state.progress.time.get_time_of_day(),
      time_factor: state.progress.time.get_clock().factor,
      camera: *state.movement.get_camera(),
      alife: state.progress.alife.get_status(&state.progress.objects),
    }
  }

  /// The time of day as a clock shows it, `hh:mm`.
  pub(crate) fn format_time_of_day(&self) -> String {
    let minutes: u32 = (self.time_of_day / 60.0) as u32;

    format!("{:02}:{:02}", minutes / 60, minutes % 60)
  }
}
