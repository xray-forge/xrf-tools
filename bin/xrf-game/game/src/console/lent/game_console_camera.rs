use std::time::Instant;

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::GameLoop;
use xrf_game_movement::MovementCamera;

use crate::console::game_console_switch::GameConsoleSwitch;
use crate::state::game_state::GameState;
use crate::view::game_viewpoint::GameViewpoint;

/// What the view follows as the camera commands are lent it for a line, with the running game's loop the actor's view
/// is read from. Nothing here reaches the loop: the free camera is presentation's, so it is never recorded and works
/// while the game is paused and during a replay.
pub(crate) struct GameConsoleCamera<'a> {
  /// What the view follows, which the commands switch.
  pub viewpoint: &'a GameViewpoint,
  /// The running game's loop, the actor's view read from its latest frames.
  pub game_loop: &'a GameLoop<GameState>,
}

impl GameConsoleCamera<'_> {
  /// `free_camera [on|off]`: has the view follow a free camera starting where the actor's view stands now, so nothing
  /// jumps, or the actor again; switches with no argument.
  pub(crate) fn switch(&self, argument: Option<&str>) -> ConsoleAnswer {
    let is_free: bool = match GameConsoleSwitch::read(argument.unwrap_or_default()) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => !self.viewpoint.is_free(),
      Err(refusal) => return refusal,
    };

    if is_free { self.fly() } else { self.follow_actor() }
  }

  /// Starts the free camera at the actor's view as the next frame would draw it.
  fn fly(&self) -> ConsoleAnswer {
    let now: Instant = Instant::now();
    let Some(camera): Option<MovementCamera> = self.viewpoint.read_actor_camera(self.game_loop.get_feed(), now) else {
      return ConsoleAnswer::fail("The game has stepped no tick yet: there is no view to fly from");
    };

    if !self.viewpoint.follow_free(camera, now) {
      return ConsoleAnswer::succeed(vec![String::from("The free camera flies already")]);
    }

    let speed: f32 = self
      .viewpoint
      .get_free_flight()
      .map_or(0.0, |flight| flight.get_speed());

    ConsoleAnswer::succeed(vec![format!(
      "Free camera at x {:.1} y {:.1} z {:.1}, {speed} m/s; the actor stands where it was",
      camera.position.x, camera.position.y, camera.position.z
    )])
  }

  /// Has the view follow the actor again.
  fn follow_actor(&self) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![String::from(if self.viewpoint.follow_actor() {
      "Free camera off: the view follows the actor"
    } else {
      "The view follows the actor already"
    })])
  }
}
