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
use crate::view::game_sight_view::GameSightView;
use crate::view::game_view_marks::GameViewMarks;
use crate::view::game_view_state::GameViewState;
use crate::view::game_view_target::GameViewTarget;

/// Owner of the view target (`GameViewTarget`), the actor's control rotation and the camera effects of the actor's
/// view.
///
/// The main thread changes them, and every reader of the camera goes through this type. The loop keeps control of the
/// actor.
///
/// Only the drawn view has the camera effects and reports jumps, as it alone sees both the actor's teleports and the
/// free camera's cuts. The manager therefore also holds the cover over a jump (`GameCover`). The marks of the last
/// drawn frame belong to the `GameViewProvider`, which is new for each level.
#[derive(Debug, Default)]
pub struct GameCameraManager {
  /// Control rotation of the actor.
  control_rotation: Arc<GameControlRotation>,
  view: Mutex<GameViewState>,
  /// Camera effects of the drawn actor view, advanced by the view provider's frames.
  effects: Mutex<GameCameraEffects>,
  /// Way of the actor's eye to the sight aimed through, advanced by the view provider's frames.
  sights: Mutex<GameSightView>,
  /// Black cover of the drawn view across a jump.
  cover: Mutex<GameCover>,
}

impl GameCameraManager {
  /// Returns the actor's control rotation.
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

  /// Returns the camera of the view target at `now` from `read`, without camera effects.
  pub(crate) fn get_camera(&self, read: &LoopRead<GameFrame>, now: Instant) -> MovementCamera {
    match self.get_view_target() {
      GameViewTarget::Actor => self.get_actor_camera(read),
      GameViewTarget::FreeCamera(flight) => flight.get_camera(now),
    }
  }

  /// Returns the camera to draw at `now` from `read`, with the camera effects of the actor's view and the view's jump.
  ///
  /// The jump is the strongest since the marks in `drawn`, which this frame replaces; without marks it is a cut. Only
  /// the view provider may call it, once a frame, since each call advances the effects.
  pub(crate) fn get_drawn_camera(
    &self,
    read: &LoopRead<GameFrame>,
    now: Instant,
    drawn: &mut Option<GameViewMarks>,
  ) -> GameDrawnCamera {
    // The view is read once, so a target changed meanwhile never gives the actor's effects or teleports to a free
    // camera.
    let view: GameViewState = *self.lock();
    let mut effects: MutexGuard<'_, GameCameraEffects> = self.effects.lock().unwrap_or_else(PoisonError::into_inner);
    let seconds: f32 = effects.advance_to(now, read.is_paused);
    let camera: MovementCamera = match view.target {
      GameViewTarget::Actor => effects.apply(&self.get_actor_camera(read), &read.latest, seconds),
      GameViewTarget::FreeCamera(flight) => flight.get_camera(now),
    };
    let is_actor: bool = view.target == GameViewTarget::Actor;
    let mut sights: MutexGuard<'_, GameSightView> = self.lock_sights();

    sights.advance(read.latest.state.hand.as_ref().filter(|_| is_actor), seconds);

    let marks: GameViewMarks = GameViewMarks {
      restores: read.latest.restores,
      teleports: read.latest.state.teleports,
      cuts: view.cuts,
    };
    let before: Option<GameViewMarks> = drawn.replace(marks);
    let told: Option<TeleportKind> = match before {
      Some(before) => marks.find_teleport_since(&before, is_actor),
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
      magnification: if is_actor { sights.get_magnification() } else { 1.0 },
    }
  }

  /// Returns how many times larger the actor's view shows things by the sight aimed through, 1 without one.
  pub(crate) fn get_magnification(&self) -> f32 {
    self.lock_sights().get_magnification()
  }

  /// Returns the number of the cut declared for the latest restored save, 0 before any.
  ///
  /// A load reads it before the loop can restore the save, then waits for a later cut to settle.
  pub(crate) fn get_restored_cut(&self) -> u64 {
    self.lock().restored
  }

  /// Returns the number of the latest declared cut, 0 before any.
  pub(crate) fn get_declared_cut(&self) -> u64 {
    self.lock().declared
  }

  /// Returns the number of a newly declared cut, recording it as the latest restore's when `is_restore`.
  fn declare_cut(&self, is_restore: bool) -> u64 {
    let mut view: MutexGuard<'_, GameViewState> = self.lock();

    view.declared += 1;

    if is_restore {
      view.restored = view.declared;
    }

    view.declared
  }

  /// Returns the view's camera at `now` from `snapshots`, without camera effects, or `None` before the first loop
  /// frame.
  pub fn read_camera(&self, snapshots: &LoopSnapshots<GameFrame>, now: Instant) -> Option<MovementCamera> {
    snapshots.read(now).map(|read| self.get_camera(&read, now))
  }

  /// Returns the actor's camera at `now` from `snapshots`, or `None` before the first loop frame.
  pub(crate) fn read_actor_camera(&self, snapshots: &LoopSnapshots<GameFrame>, now: Instant) -> Option<MovementCamera> {
    snapshots.read(now).map(|read| self.get_actor_camera(&read))
  }

  /// Returns the actor's camera from `read`.
  ///
  /// It faces the current control rotation without delay, turned by the game's view (`GameFrame::view`), and leans with
  /// the actor (`MovementCamera::leaned`). Position, lean and view are interpolated between the two latest ticks, one
  /// tick behind. They hold at the latest tick when the next is late, after a teleport or a restore between the two,
  /// and while paused.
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
    // The game's view is the look past the heading that the loop aims by, interpolated between ticks.
    let heading: MovementHeading = self.control_rotation.get().turned(view.yaw, view.pitch);

    MovementCamera::facing(position, heading).leaned(lean, eye)
  }

  /// Returns the actor's feet at the `latest` tick, where the developer tools mark the actor, which has no model.
  pub fn get_actor_feet(latest: &LoopFrame<GameFrame>) -> Vec3 {
    latest.state.feet
  }

  /// Returns the free camera's flight as last changed, or `None` while the view follows the actor.
  pub fn get_free_flight(&self) -> Option<GameFreeFlight> {
    self.get_view_target().get_flight().copied()
  }

  /// Replaces the camera effects of the actor's view by `effects`.
  pub(crate) fn set_effects(&self, effects: GameCameraEffects) {
    *self.effects.lock().unwrap_or_else(PoisonError::into_inner) = effects;
  }

  /// Starts a free camera at `camera`, the actor's view as drawn, returning false when one already flies.
  ///
  /// The view continues from there without a jump; `stand_free` places the camera elsewhere.
  pub fn follow_free(&self, camera: MovementCamera, now: Instant) -> bool {
    let mut view: MutexGuard<'_, GameViewState> = self.lock();

    if matches!(view.target, GameViewTarget::FreeCamera(_)) {
      return false;
    }

    view.target = GameViewTarget::FreeCamera(GameFreeFlight::new(camera, now));

    true
  }

  /// Covers the view from `now` until the cut of its next jump settles or the deadline passes (`GameCover::ask`).
  ///
  /// That jump is drawn as a cut, however short.
  pub(crate) fn cover(&self, now: Instant) {
    self.lock_cover().ask(now);
  }

  /// Covers the view from `now` for a level about to be shown, until its scene settles its first cut
  /// (`GameCover::ask_level`).
  ///
  /// The deadline counts from the level's showing.
  pub(crate) fn cover_level(&self, now: Instant) {
    self.lock_cover().ask_level(now);
  }

  /// Notes that the level the cover waits for shows from `now` (`GameCover::show_level`).
  pub(crate) fn show_covered_level(&self, now: Instant) {
    self.lock_cover().show_level(now);
  }

  /// Removes the cover at once, as for a jump that was refused.
  pub(crate) fn withdraw_cover(&self) {
    self.lock_cover().withdraw();
  }

  /// Advances the cover to `now` with the renderer's `settle` (`GameCover::advance`).
  pub(crate) fn advance_cover(&self, settle: RenderSettleReport, now: Instant) {
    self.lock_cover().advance(settle, now);
  }

  /// Places the free camera at `camera` as a cut, starting one when none flies.
  pub fn stand_free(&self, camera: MovementCamera, now: Instant) {
    let mut view: MutexGuard<'_, GameViewState> = self.lock();

    match &mut view.target {
      GameViewTarget::FreeCamera(flight) => flight.stand(camera, now),
      GameViewTarget::Actor => view.target = GameViewTarget::FreeCamera(GameFreeFlight::new(camera, now)),
    }

    view.cuts += 1;
  }

  /// Returns the view to the actor as a cut, returning whether it followed something else.
  pub(crate) fn follow_actor(&self) -> bool {
    let mut view: MutexGuard<'_, GameViewState> = self.lock();

    if view.target == GameViewTarget::Actor {
      return false;
    }

    view.target = GameViewTarget::Actor;
    view.cuts += 1;

    true
  }

  /// Turns the free camera by mouse counts at `sensitivity` radians per count, if one flies.
  pub(crate) fn turn_free(&self, dx: f32, dy: f32, sensitivity: f32, now: Instant) {
    self.with_flight(|flight| flight.turn(dx, dy, sensitivity, now));
  }

  /// Passes a movement key's press or release, or a release of all keys, to the free camera, if one flies.
  pub(crate) fn press_free(&self, kind: MovementInputKind, now: Instant) {
    self.with_flight(|flight| flight.press(kind, now));
  }

  /// Scales the free camera's speed by wheel `notches`, if one flies.
  pub(crate) fn scale_free_speed(&self, notches: f32, now: Instant) {
    self.with_flight(|flight| flight.scale_speed(notches, now));
  }

  /// Runs `act` on the free camera's flight, if one flies.
  fn with_flight(&self, act: impl FnOnce(&mut GameFreeFlight)) {
    let mut view: MutexGuard<'_, GameViewState> = self.lock();

    if let GameViewTarget::FreeCamera(flight) = &mut view.target {
      act(flight);
    }
  }

  fn lock(&self) -> MutexGuard<'_, GameViewState> {
    self.view.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn lock_sights(&self) -> MutexGuard<'_, GameSightView> {
    self.sights.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn lock_cover(&self) -> MutexGuard<'_, GameCover> {
    self.cover.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
