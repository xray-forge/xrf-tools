use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_game_contract::{MovementHeading, MovementInputKind, ViewState};
use xrf_game_loop::{LoopFrame, LoopRead, LoopSnapshots};
use xrf_game_movement::MovementCamera;
use xrf_game_objects::TeleportKind;
use xrf_game_state::GameFrame;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderSettleReport;

use crate::view::camera_effects::game_camera_effects::GameCameraEffects;
use crate::view::game_control_rotation::GameControlRotation;
use crate::view::game_cover::GameCover;
use crate::view::game_drawn_camera::GameDrawnCamera;
use crate::view::game_free_flight::GameFreeFlight;
use crate::view::game_view::GameView;
use crate::view::game_view_marks::GameViewMarks;
use crate::view::game_view_target::GameViewTarget;

/// Single owner of the view target (`GameViewTarget`), the actor control rotation and the actor view's camera effects.
/// The main thread changes them, and the view provider asks the manager for each frame camera; every camera reader goes
/// through it, while control stays with the loop. The actor camera is interpolated between the two latest ticks unless
/// a teleport or a load happened between them; only the drawn view carries the camera effects and tells its jumps, the
/// one place that sees both the actor's teleports and the free camera's own, and so the one that holds a cover asked
/// over a jump (`GameCover`). What a view last drew is its drawer's (`GameViewProvider`), made anew with each level
/// shown, so a new game or level never reads as moved on.
#[derive(Debug, Default)]
pub struct GameCameraManager {
  /// Actor control rotation, turned by presentation.
  control_rotation: Arc<GameControlRotation>,
  view: Mutex<GameView>,
  /// Camera effects over the drawn actor view, run by the view provider's frames.
  effects: Mutex<GameCameraEffects>,
  /// Black over the drawn view across a jump asked to be hidden.
  cover: Mutex<GameCover>,
}

impl GameCameraManager {
  /// Returns the actor control rotation.
  pub fn get_control_rotation(&self) -> &Arc<GameControlRotation> {
    &self.control_rotation
  }

  /// Returns the current view target.
  pub fn get_view_target(&self) -> GameViewTarget {
    self.lock().target
  }

  /// Returns whether the view follows the free camera.
  pub(crate) fn is_free(&self) -> bool {
    matches!(self.lock().target, GameViewTarget::FreeCamera(_))
  }

  /// Returns the view camera at `now` from `read`, by the view target.
  pub(crate) fn get_camera(&self, read: &LoopRead<GameFrame>, now: Instant) -> MovementCamera {
    match self.get_view_target() {
      GameViewTarget::Actor => self.get_actor_camera(read),
      GameViewTarget::FreeCamera(flight) => flight.get_camera(now),
    }
  }

  /// Returns the view camera as drawn at `now` from `read`: the view target's camera, with the camera effects over the
  /// actor's, and the strongest jump since the frame its drawer last drew on `drawn`, which this frame replaces; the
  /// first, on none, is a cut. Only the view provider reads it, once a frame, since each read runs the effects on.
  pub(crate) fn get_drawn_camera(
    &self,
    read: &LoopRead<GameFrame>,
    now: Instant,
    drawn: &mut Option<GameViewMarks>,
  ) -> GameDrawnCamera {
    // One read of the view, so a target changed meanwhile never takes the actor's effects
    // or teleports to a free camera.
    let view: GameView = *self.lock();
    let mut effects: MutexGuard<'_, GameCameraEffects> = self.effects.lock().unwrap_or_else(PoisonError::into_inner);
    let seconds: f32 = effects.advance_to(now, read.is_paused);
    let camera: MovementCamera = match view.target {
      GameViewTarget::Actor => effects.apply(&self.get_actor_camera(read), &read.latest, seconds),
      GameViewTarget::FreeCamera(flight) => flight.get_camera(now),
    };
    let marks: GameViewMarks = GameViewMarks {
      restores: read.latest.restores,
      teleports: read.latest.state.teleports,
      cuts: view.cuts,
    };
    let before: Option<GameViewMarks> = drawn.replace(marks);
    let told: Option<TeleportKind> = match before {
      Some(before) => marks.find_teleport_since(&before, view.target == GameViewTarget::Actor),
      None => Some(TeleportKind::Cut),
    };
    let mut cover: MutexGuard<'_, GameCover> = self.lock_cover();
    let teleport: Option<TeleportKind> = cover.take_teleport(told);
    let cut: u64 = if teleport == Some(TeleportKind::Cut) {
      let is_restore: bool = before.is_some_and(|before| before.restores != marks.restores);
      let cut: u64 = self.declare_cut(is_restore);

      cover.number_cut(cut);

      cut
    } else {
      view.declared
    };

    GameDrawnCamera {
      camera,
      teleport,
      cut,
      fade: cover.get_fade(now),
    }
  }

  /// Returns the number of the cut declared for the latest load put in place, 0 before any: a load waiting for its own
  /// reads it before the loop can put the save in place, and waits for a later one to settle.
  pub(crate) fn get_restored_cut(&self) -> u64 {
    self.lock().restored
  }

  /// Numbers the cut a drawn frame declares, the next after the latest, marking it the cut of a load put in place
  /// where it is one (`is_restore`).
  fn declare_cut(&self, is_restore: bool) -> u64 {
    let mut view: MutexGuard<'_, GameView> = self.lock();

    view.declared += 1;

    if is_restore {
      view.restored = view.declared;
    }

    view.declared
  }

  /// Returns the view camera at `now` from `snapshots` as the view provider reads it, without camera effects, for a
  /// reader on another thread;
  /// `None` before the first loop frame.
  pub fn read_camera(&self, snapshots: &LoopSnapshots<GameFrame>, now: Instant) -> Option<MovementCamera> {
    snapshots.read(now).map(|read| self.get_camera(&read, now))
  }

  /// Returns the actor eyes at `now` from `snapshots` as the view provider would draw them; `None` before the first
  /// loop frame.
  pub(crate) fn read_actor_camera(&self, snapshots: &LoopSnapshots<GameFrame>, now: Instant) -> Option<MovementCamera> {
    snapshots.read(now).map(|read| self.get_actor_camera(&read))
  }

  /// Returns the actor eyes from `read`, facing the current control rotation without delay turned by the game's view
  /// (`GameFrame::view`), and leaning with the actor (`MovementCamera::leaned`). The position, the lean and the view
  /// are interpolated a tick behind between the two latest ticks, so changes within a tick are drawn as they happened.
  /// They hold at the latest tick when the next is late, after a teleport or a load between the two,
  /// and while the loop is paused.
  pub(crate) fn get_actor_camera(&self, read: &LoopRead<GameFrame>) -> MovementCamera {
    let previous: &GameFrame = &read.previous.state;
    let latest: &GameFrame = &read.latest.state;
    let is_held: bool = read.is_paused || GameFrame::find_teleport(&read.previous, &read.latest).is_some();
    let (position, lean, view): (Vec3, f32, ViewState) = if is_held {
      (latest.camera.position, latest.lean, latest.view)
    } else {
      (
        previous.camera.position.lerp(latest.camera.position, read.alpha),
        previous.lean + (latest.lean - previous.lean) * read.alpha,
        previous.view.lerp(latest.view, read.alpha),
      )
    };
    let eye: f32 = latest.camera.position.y - latest.feet.y;
    // The game's look past the heading, smoothed between ticks: the eye the loop aims from, drawn late.
    let heading: MovementHeading = self.control_rotation.get().turned(view.yaw, view.pitch);

    MovementCamera::facing(position, heading).leaned(lean, eye)
  }

  /// Returns the actor feet at the `latest` tick, where the developer tools mark the model-less actor while the view
  /// follows something else.
  pub fn get_actor_feet(latest: &LoopFrame<GameFrame>) -> Vec3 {
    latest.state.feet
  }

  /// Returns the free camera flight as last changed; `None` while the view follows anything else.
  pub fn get_free_flight(&self) -> Option<GameFreeFlight> {
    self.get_view_target().get_flight().copied()
  }

  /// Plays `effects` over the drawn actor view from now on, in place of any before.
  pub(crate) fn set_effects(&self, effects: GameCameraEffects) {
    *self.effects.lock().unwrap_or_else(PoisonError::into_inner) = effects;
  }

  /// Makes the view follow a free camera starting at `camera` at `now`, the actor's view as it is drawn, so the view
  /// flies on from where it stood with no jump (`stand_free` places one elsewhere); returns whether it started, false
  /// when one already flies.
  pub fn follow_free(&self, camera: MovementCamera, now: Instant) -> bool {
    let mut view: MutexGuard<'_, GameView> = self.lock();

    if matches!(view.target, GameViewTarget::FreeCamera(_)) {
      return false;
    }

    view.target = GameViewTarget::FreeCamera(GameFreeFlight::new(camera, now));

    true
  }

  /// Covers the drawn view at `now` until the cut its next jump is drawn as settles, or the cover's deadline passes
  /// (`GameCover::ask`); that jump, however short, is drawn as a cut.
  pub(crate) fn cover(&self, now: Instant) {
    self.lock_cover().ask(now);
  }

  /// Covers the drawn view at `now` for a level about to be shown anew, until it is shown and its scene settled its
  /// first cut, or the cover's deadline passes from the showing (`GameCover::ask_level`).
  pub(crate) fn cover_level(&self, now: Instant) {
    self.lock_cover().ask_level(now);
  }

  /// Notes at `now` that the level the cover waits for is shown (`GameCover::show_level`).
  pub(crate) fn show_covered_level(&self, now: Instant) {
    self.lock_cover().show_level(now);
  }

  /// Takes the cover asked for a jump that was refused back down.
  pub(crate) fn withdraw_cover(&self) {
    self.lock_cover().withdraw();
  }

  /// Advances the cover to `now` against the renderer's `settle` (`GameCover::advance`).
  pub(crate) fn advance_cover(&self, settle: RenderSettleReport, now: Instant) {
    self.lock_cover().advance(settle, now);
  }

  /// Places the free camera at `camera` at `now` and follows it, starting one when none flies; a cut either way.
  pub fn stand_free(&self, camera: MovementCamera, now: Instant) {
    let mut view: MutexGuard<'_, GameView> = self.lock();

    match &mut view.target {
      GameViewTarget::FreeCamera(flight) => flight.stand(camera, now),
      GameViewTarget::Actor => view.target = GameViewTarget::FreeCamera(GameFreeFlight::new(camera, now)),
    }

    view.cuts += 1;
  }

  /// Makes the view follow the actor again, a cut when it followed something else; returns whether it did. The next
  /// frame is computed afresh from the latest tick and the control rotation.
  pub(crate) fn follow_actor(&self) -> bool {
    let mut view: MutexGuard<'_, GameView> = self.lock();

    if view.target == GameViewTarget::Actor {
      return false;
    }

    view.target = GameViewTarget::Actor;
    view.cuts += 1;

    true
  }

  /// Turns the free camera by mouse counts at `sensitivity` radians per count at `now`; does nothing when none flies.
  pub(crate) fn turn_free(&self, dx: f32, dy: f32, sensitivity: f32, now: Instant) {
    self.with_flight(|flight| flight.turn(dx, dy, sensitivity, now));
  }

  /// Passes a movement key press or release, or a release of all keys, to the free camera at `now`; does nothing when
  /// none flies.
  pub(crate) fn press_free(&self, kind: MovementInputKind, now: Instant) {
    self.with_flight(|flight| flight.press(kind, now));
  }

  /// Scales the free camera speed by wheel `notches` at `now`; does nothing when none flies.
  pub(crate) fn scale_free_speed(&self, notches: f32, now: Instant) {
    self.with_flight(|flight| flight.scale_speed(notches, now));
  }

  /// Runs `act` on the free camera flight when one flies.
  fn with_flight(&self, act: impl FnOnce(&mut GameFreeFlight)) {
    let mut view: MutexGuard<'_, GameView> = self.lock();

    if let GameViewTarget::FreeCamera(flight) = &mut view.target {
      act(flight);
    }
  }

  fn lock(&self) -> MutexGuard<'_, GameView> {
    self.view.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn lock_cover(&self) -> MutexGuard<'_, GameCover> {
    self.cover.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
