use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_movement::{MovementCamera, MovementHeading};
use xrf_math::glam::Vec3;

use crate::console::read::game_console_read::GameConsoleRead;
use crate::state::game_state::GameState;
use crate::state::game_status::GameStatus;

/// `status`'s read: where the game stands, as the bridge's status tells it.
pub(crate) struct GameStatusRead;

impl GameConsoleRead for GameStatusRead {
  type Report = GameStatus;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameStatus {
    GameStatus::read(stepper)
  }

  fn describe(status: GameStatus) -> ConsoleAnswer {
    let camera: MovementCamera = status.camera;
    let position: Vec3 = camera.position;
    let heading: MovementHeading = camera.get_heading();

    ConsoleAnswer::succeed(vec![
      format!(
        "Tick {}, {} game time at {} game seconds a second",
        status.tick,
        status.format_time_of_day(),
        status.time_factor
      ),
      format!(
        "Camera at x {:.1} y {:.1} z {:.1}, heading {:.1}°, pitch {:.1}°",
        position.x,
        position.y,
        position.z,
        heading.yaw.to_degrees(),
        heading.pitch.to_degrees()
      ),
      format!(
        "{} objects, {} online, {} squads of {} members",
        status.alife.objects, status.alife.online, status.alife.squads, status.alife.members
      ),
    ])
  }
}
