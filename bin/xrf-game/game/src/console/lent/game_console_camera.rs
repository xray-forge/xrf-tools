use std::sync::Arc;
use std::time::Instant;

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopFeed};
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
use crate::view::game_viewpoint::GameViewpoint;

/// What the view follows as the camera commands are lent it for a line, with the running game's loop the actor's view
/// is read from. Nothing here reaches the loop: the free camera is presentation's, so it is never recorded and works
/// while the game is paused and during a replay.
pub(crate) struct GameConsoleCamera<'a> {
  /// What the view follows, which the commands switch; shared, as `goto` stands the free camera once the loop answers.
  pub viewpoint: &'a Arc<GameViewpoint>,
  /// The running game's loop, the actor's view read from its latest frames.
  pub game_loop: &'a GameLoop<GameState>,
}

impl GameConsoleCamera<'_> {
  /// How far from an object `goto` stands the free camera, metres along the ground.
  pub(crate) const GOTO_DISTANCE: f32 = 4.0;

  /// How high over an object's feet `goto` stands the free camera, in metres.
  pub(crate) const GOTO_HEIGHT: f32 = 2.0;

  /// How high over an object's feet `goto` looks, in metres: a stalker's chest, still above an item on the ground.
  pub(crate) const GOTO_LOOK_HEIGHT: f32 = 1.0;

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

  /// `goto <id>`: asks the loop where object `id` is shown, then stands the free camera a few metres off it, looking at
  /// it, starting the flight where none flies; answered once the loop read it. Refused for a line naming no id, an
  /// object the registry holds none of, and one shown on another level than the actor's.
  pub(crate) fn go_to(&self, line: &str) -> ConsoleReply {
    let word: &str = line.trim();
    let Some(id) = word.parse::<u64>().ok().and_then(ObjectId::of_raw) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{word}' is no object id: give its number, as find and the A-Life and inspector panels write it"
      )));
    };
    let viewpoint: Arc<GameViewpoint> = Arc::clone(self.viewpoint);
    let feed: Arc<LoopFeed<GameFrame>> = Arc::clone(self.game_loop.get_feed());

    ConsoleReply::Later(GameGotoRead { id }.ask(
      self.game_loop,
      move |report: GameGotoReport| Self::stand_near(&report, &viewpoint, &feed, Instant::now()),
      ConsoleReply::LOST,
    ))
  }

  /// The free camera `goto` stands near an object shown at `target`: `GOTO_DISTANCE` off it along the ground on the
  /// side the view stands, `from`, or before it along `-z` where the view stands over it or nowhere yet, raised
  /// `GOTO_HEIGHT`, and looking at it `GOTO_LOOK_HEIGHT` up.
  pub(crate) fn place_near(target: Vec3, from: Option<Vec3>) -> MovementCamera {
    let away: Vec3 = from
      .and_then(|from| Vec3::new(from.x - target.x, 0.0, from.z - target.z).try_normalize())
      .unwrap_or(Vec3::NEG_Z);

    MovementCamera::looking_at(
      target + away * Self::GOTO_DISTANCE + Vec3::Y * Self::GOTO_HEIGHT,
      target + Vec3::Y * Self::GOTO_LOOK_HEIGHT,
    )
  }

  /// Stands the free camera of `viewpoint` near the object `report` found, at `now`, on the side the view drawn from
  /// `feed` stands; or answers why it cannot.
  fn stand_near(
    report: &GameGotoReport,
    viewpoint: &GameViewpoint,
    feed: &LoopFeed<GameFrame>,
    now: Instant,
  ) -> ConsoleAnswer {
    let object: &GameGotoObject = match report.find_shown() {
      Ok(object) => object,
      Err(reason) => return ConsoleAnswer::fail(reason),
    };
    let from: Option<Vec3> = viewpoint.read_camera(feed, now).map(|camera| camera.position);
    let camera: MovementCamera = Self::place_near(object.position, from);

    viewpoint.stand_free(camera, now);

    let mut lines: Vec<String> = report.describe_place(object);

    lines.push(format!(
      "Free camera at x {:.1} y {:.1} z {:.1}, looking at it; the actor stands where it was",
      camera.position.x, camera.position.y, camera.position.z
    ));

    ConsoleAnswer::succeed(lines)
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
