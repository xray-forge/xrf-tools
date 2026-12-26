use std::sync::Arc;
use std::time::Instant;

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopSnapshots};
use xrf_game_movement::MovementCamera;
use xrf_game_objects::ObjectId;
use xrf_game_server::{GameGotoObject, GameGotoRead, GameGotoReport, GameRead};
use xrf_game_state::{GameFrame, GameState};
use xrf_math::glam::Vec3;

use crate::view::game_camera_manager::GameCameraManager;

/// View target lent to camera commands, with the loop the actor's view is read from.
///
/// The commands send nothing to the loop to move the view, so they are never recorded and work while paused or
/// replaying.
pub(crate) struct GameConsoleCamera<'a> {
  /// View target the commands switch, shared because `goto` places the free camera once the loop answers.
  pub(crate) camera_manager: &'a Arc<GameCameraManager>,
  /// Running game loop, the source of the actor's view.
  pub(crate) game_loop: &'a GameLoop<GameState>,
}

impl GameConsoleCamera<'_> {
  /// Horizontal distance of the `goto` camera from the object, in metres.
  pub(crate) const GOTO_DISTANCE: f32 = 4.0;

  /// Height of the `goto` camera above the object's feet, in metres.
  pub(crate) const GOTO_HEIGHT: f32 = 2.0;

  /// Height above the object's feet the `goto` camera looks at, in metres.
  pub(crate) const GOTO_LOOK_HEIGHT: f32 = 1.0;

  /// Runs `camera free [on|off]`: starts the free camera at the actor's current view or follows the actor again.
  ///
  /// `None` switches between the two.
  pub(crate) fn switch(&self, switch: Option<bool>) -> ConsoleAnswer {
    let is_free: bool = switch.unwrap_or_else(|| !self.camera_manager.is_free());

    if is_free { self.fly() } else { self.follow_actor() }
  }

  /// Runs `camera goto <id>`: requests the place of object `raw` from the loop, then puts the free camera near it.
  ///
  /// It refuses an invalid id, an unknown object, and an object on another level than the actor's.
  pub(crate) fn go_to(&self, raw: u64) -> ConsoleReply {
    let Some(id) = ObjectId::of_raw(raw) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{raw}' is no object id: give its number, as find and the A-Life and inspector panels write it"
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

  /// Returns the `goto` camera for an object at `target`, on the side of `from`.
  ///
  /// It stands along `-z` when `from` is directly above or absent.
  pub(crate) fn place_near(target: Vec3, from: Option<Vec3>) -> MovementCamera {
    let away: Vec3 = from
      .and_then(|from| Vec3::new(from.x - target.x, 0.0, from.z - target.z).try_normalize())
      .unwrap_or(Vec3::NEG_Z);

    MovementCamera::looking_at(
      target + away * Self::GOTO_DISTANCE + Vec3::Y * Self::GOTO_HEIGHT,
      target + Vec3::Y * Self::GOTO_LOOK_HEIGHT,
    )
  }

  /// Places the free camera near the object of `report`, on the side of the current view, or answers why it cannot.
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

  /// Starts the free camera at the actor's view.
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

  /// Returns the view to the actor.
  fn follow_actor(&self) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![String::from(if self.camera_manager.follow_actor() {
      "Free camera off: the view follows the actor"
    } else {
      "The view follows the actor already"
    })])
  }
}
