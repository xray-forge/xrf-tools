use std::sync::Arc;
use std::time::Instant;

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopSnapshots};
use xrf_game_movement::MovementCamera;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::console::game_console_switch::GameConsoleSwitch;
use crate::read::find::game_goto_object::GameGotoObject;
use crate::read::find::game_goto_read::GameGotoRead;
use crate::read::find::game_goto_report::GameGotoReport;
use crate::read::game_read::GameRead;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;
use crate::view::game_camera_manager::GameCameraManager;

/// View target lent to camera commands, with the loop the actor's view is read from. Nothing reaches the loop: the free
/// camera belongs to presentation, so it is never recorded and works while paused or replaying.
pub(crate) struct GameConsoleCamera<'a> {
  /// View target the commands switch; shared, since `goto` places the free camera once the loop answers.
  pub camera_manager: &'a Arc<GameCameraManager>,
  /// Running game loop, source of the actor's view.
  pub game_loop: &'a GameLoop<GameState>,
}

impl GameConsoleCamera<'_> {
  /// Horizontal `goto` distance from the object in metres.
  pub(crate) const GOTO_DISTANCE: f32 = 4.0;

  /// `goto` camera height above the object's feet in metres.
  pub(crate) const GOTO_HEIGHT: f32 = 2.0;

  /// `goto` look height above the object's feet in metres, about chest height.
  pub(crate) const GOTO_LOOK_HEIGHT: f32 = 1.0;

  /// Runs `free_camera [on|off]`: starts a free camera at the actor's current view, or follows the actor again;
  /// switches without an argument.
  pub(crate) fn switch(&self, argument: Option<&str>) -> ConsoleAnswer {
    let is_free: bool = match GameConsoleSwitch::read(argument.unwrap_or_default()) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => !self.camera_manager.is_free(),
      Err(refusal) => return refusal,
    };

    if is_free { self.fly() } else { self.follow_actor() }
  }

  /// Runs `goto <id>`: asks the loop where object `id` is shown, then places the free camera a few metres off, looking
  /// at it. Refuses a missing id, an unknown object, or one on another level than the actor's.
  pub(crate) fn go_to(&self, line: &str) -> ConsoleReply {
    let word: &str = line.trim();
    let Some(id) = word.parse::<u64>().ok().and_then(ObjectId::of_raw) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{word}' is no object id: give its number, as find and the A-Life and inspector panels write it"
      )));
    };
    let camera_manager: Arc<GameCameraManager> = Arc::clone(self.camera_manager);
    let snapshots: Arc<LoopSnapshots<GameFrame>> = Arc::clone(self.game_loop.get_snapshots());

    ConsoleReply::Later(GameGotoRead { id }.ask(
      self.game_loop,
      move |report: GameGotoReport| Self::stand_near(&report, &camera_manager, &snapshots, Instant::now()),
      ConsoleReply::LOST,
    ))
  }

  /// Returns the `goto` camera for an object at `target`: `GOTO_DISTANCE` off on the side of `from` (or along `-z` when
  /// `from` is above or absent), `GOTO_HEIGHT` up, looking `GOTO_LOOK_HEIGHT` above its feet.
  pub(crate) fn place_near(target: Vec3, from: Option<Vec3>) -> MovementCamera {
    let away: Vec3 = from
      .and_then(|from| Vec3::new(from.x - target.x, 0.0, from.z - target.z).try_normalize())
      .unwrap_or(Vec3::NEG_Z);

    MovementCamera::looking_at(
      target + away * Self::GOTO_DISTANCE + Vec3::Y * Self::GOTO_HEIGHT,
      target + Vec3::Y * Self::GOTO_LOOK_HEIGHT,
    )
  }

  /// Places the free camera of `camera_manager` near the object `report` found, on the side of the view from
  /// `snapshots`, or answers why not.
  fn stand_near(
    report: &GameGotoReport,
    camera_manager: &GameCameraManager,
    snapshots: &LoopSnapshots<GameFrame>,
    now: Instant,
  ) -> ConsoleAnswer {
    let object: &GameGotoObject = match report.find_shown() {
      Ok(object) => object,
      Err(reason) => return ConsoleAnswer::fail(reason),
    };
    let from: Option<Vec3> = camera_manager.read_camera(snapshots, now).map(|camera| camera.position);
    let camera: MovementCamera = Self::place_near(object.position, from);

    camera_manager.stand_free(camera, now);

    let mut lines: Vec<String> = report.describe_place(object);

    lines.push(format!(
      "Free camera at x {:.1} y {:.1} z {:.1}, looking at it; the actor stands where it was",
      camera.position.x, camera.position.y, camera.position.z
    ));

    ConsoleAnswer::succeed(lines)
  }

  /// Starts the free camera at the actor's next-frame view.
  fn fly(&self) -> ConsoleAnswer {
    let now: Instant = Instant::now();
    let Some(camera): Option<MovementCamera> = self
      .camera_manager
      .read_actor_camera(self.game_loop.get_snapshots(), now)
    else {
      return ConsoleAnswer::fail("The game has stepped no tick yet: there is no view to fly from");
    };

    if !self.camera_manager.follow_free(camera, now) {
      return ConsoleAnswer::succeed(vec![String::from("The free camera flies already")]);
    }

    let speed: f32 = self
      .camera_manager
      .get_free_flight()
      .map_or(0.0, |flight| flight.get_speed());

    ConsoleAnswer::succeed(vec![format!(
      "Free camera at x {:.1} y {:.1} z {:.1}, {speed} m/s; the actor stands where it was",
      camera.position.x, camera.position.y, camera.position.z
    )])
  }

  /// Follows the actor again.
  fn follow_actor(&self) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![String::from(if self.camera_manager.follow_actor() {
      "Free camera off: the view follows the actor"
    } else {
      "The view follows the actor already"
    })])
  }
}
