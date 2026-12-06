use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_game_combat::ViewState;
use xrf_game_loop::{LoopFrame, LoopRead, LoopSnapshots};
use xrf_game_movement::{MovementCamera, MovementHeading, MovementInputKind};
use xrf_math::glam::Vec3;

use crate::input::game_control_rotation::GameControlRotation;
use crate::state::game_frame::GameFrame;
use crate::view::camera_effects::game_camera_effects::GameCameraEffects;
use crate::view::game_free_flight::GameFreeFlight;
use crate::view::game_view_target::GameViewTarget;

/// Single owner of the view target (`GameViewTarget`), the actor control rotation and the actor view's camera effects.
/// The main thread changes them, and the view provider asks the manager for each frame camera; every camera reader goes
/// through it, while control stays with the loop. The actor camera is interpolated between the two latest ticks unless
/// a teleport happened between them; only the drawn view carries the camera effects.
#[derive(Debug, Default)]
pub struct GameCameraManager {
  /// Actor control rotation, turned by presentation.
  control_rotation: Arc<GameControlRotation>,
  view_target: Mutex<GameViewTarget>,
  /// Camera effects over the drawn actor view, run by the view provider's frames.
  effects: Mutex<GameCameraEffects>,
}

impl GameCameraManager {
  /// Returns the actor control rotation.
  pub fn get_control_rotation(&self) -> &Arc<GameControlRotation> {
    &self.control_rotation
  }

  /// Returns the current view target.
  pub fn get_view_target(&self) -> GameViewTarget {
    *self.lock()
  }

  /// Returns whether the view follows the free camera.
  pub fn is_free(&self) -> bool {
    matches!(*self.lock(), GameViewTarget::FreeCamera(_))
  }

  /// Returns the view camera at `now` from `read` of `snapshots`, by the view target.
  pub fn get_camera(
    &self,
    snapshots: &LoopSnapshots<GameFrame>,
    read: &LoopRead<GameFrame>,
    now: Instant,
  ) -> MovementCamera {
    match self.get_view_target() {
      GameViewTarget::Actor => self.get_actor_camera(snapshots, read),
      GameViewTarget::FreeCamera(flight) => flight.get_camera(now),
    }
  }

  /// Returns the view camera as drawn at `now` from `read` of `snapshots`: the view target's camera, with the camera
  /// effects over the actor's. Only the view provider reads it, once a frame, since each read runs the effects on.
  pub fn get_drawn_camera(
    &self,
    snapshots: &LoopSnapshots<GameFrame>,
    read: &LoopRead<GameFrame>,
    now: Instant,
  ) -> MovementCamera {
    // One read of the target, so a target changed meanwhile never takes the actor's effects to a free camera.
    let view_target: GameViewTarget = self.get_view_target();
    let mut effects: MutexGuard<'_, GameCameraEffects> = self.effects.lock().unwrap_or_else(PoisonError::into_inner);
    let seconds: f32 = effects.advance_to(now, snapshots.is_paused());

    match view_target {
      GameViewTarget::Actor => effects.apply(&self.get_actor_camera(snapshots, read), &read.latest, seconds),
      GameViewTarget::FreeCamera(flight) => flight.get_camera(now),
    }
  }

  /// Returns the view camera at `now` from `snapshots` as the view provider reads it, without camera effects, for a
  /// reader on another thread;
  /// `None` before the first loop frame.
  pub fn read_camera(&self, snapshots: &LoopSnapshots<GameFrame>, now: Instant) -> Option<MovementCamera> {
    snapshots.read(now).map(|read| self.get_camera(snapshots, &read, now))
  }

  /// Returns the actor eyes at `now` from `snapshots` as the view provider would draw them; `None` before the first
  /// loop frame.
  pub fn read_actor_camera(&self, snapshots: &LoopSnapshots<GameFrame>, now: Instant) -> Option<MovementCamera> {
    snapshots.read(now).map(|read| self.get_actor_camera(snapshots, &read))
  }

  /// Returns the actor eyes from `read` of `snapshots`, facing the current control rotation without delay turned by the
  /// game's view (`GameFrame::view`), and leaning with the actor (`MovementCamera::leaned`). The position, the lean and
  /// the view are interpolated a tick behind between the two latest ticks, so changes within a tick are drawn as they
  /// happened. They hold at the latest tick when
  /// the next is late, after a teleport between the two, and while the loop stands still.
  pub fn get_actor_camera(&self, snapshots: &LoopSnapshots<GameFrame>, read: &LoopRead<GameFrame>) -> MovementCamera {
    let previous: &GameFrame = &read.previous.state;
    let latest: &GameFrame = &read.latest.state;
    let (position, lean, view): (Vec3, f32, ViewState) = if snapshots.is_paused() || !latest.is_moved_on_from(previous)
    {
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

  /// Makes the view follow a free camera starting at `camera` at `now`; returns whether it started, false when one
  /// already flies.
  pub(crate) fn follow_free(&self, camera: MovementCamera, now: Instant) -> bool {
    let mut view_target: MutexGuard<'_, GameViewTarget> = self.lock();

    if matches!(*view_target, GameViewTarget::FreeCamera(_)) {
      return false;
    }

    *view_target = GameViewTarget::FreeCamera(GameFreeFlight::new(camera, now));

    true
  }

  /// Places the free camera at `camera` at `now` and follows it, starting one when none flies.
  pub(crate) fn stand_free(&self, camera: MovementCamera, now: Instant) {
    let mut view_target: MutexGuard<'_, GameViewTarget> = self.lock();

    match &mut *view_target {
      GameViewTarget::FreeCamera(flight) => flight.stand(camera, now),
      GameViewTarget::Actor => *view_target = GameViewTarget::FreeCamera(GameFreeFlight::new(camera, now)),
    }
  }

  /// Makes the view follow the actor again; returns whether it followed something else. The next frame is computed
  /// afresh from the latest tick and the control rotation.
  pub(crate) fn follow_actor(&self) -> bool {
    std::mem::take(&mut *self.lock()) != GameViewTarget::Actor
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
    let mut view_target: MutexGuard<'_, GameViewTarget> = self.lock();

    if let GameViewTarget::FreeCamera(flight) = &mut *view_target {
      act(flight);
    }
  }

  fn lock(&self) -> MutexGuard<'_, GameViewTarget> {
    self.view_target.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
