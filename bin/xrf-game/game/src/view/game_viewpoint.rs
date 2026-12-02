use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopRead, LoopSnapshots};
use xrf_game_movement::{MovementCamera, MovementInputKind};
use xrf_math::glam::Vec3;

use crate::input::game_look::GameLook;
use crate::state::game_frame::GameFrame;
use crate::view::game_followed::GameFollowed;
use crate::view::game_free_flight::GameFreeFlight;

/// Single owner of the view follow target (`GameFollowed`), shared like the look. The main thread changes it, and the
/// view provider asks it for each frame camera; every camera reader goes through it, while control stays with the loop.
/// The actor camera is interpolated between the two latest ticks unless a teleport happened between them.
#[derive(Debug, Default)]
pub struct GameViewpoint {
  /// Actor look, turned by presentation.
  look: Arc<GameLook>,
  followed: Mutex<GameFollowed>,
}

impl GameViewpoint {
  /// Returns the actor look.
  pub fn get_look(&self) -> &Arc<GameLook> {
    &self.look
  }

  /// Returns the current follow target.
  pub fn get_followed(&self) -> GameFollowed {
    *self.lock()
  }

  /// Returns whether the view follows the free camera.
  pub fn is_free(&self) -> bool {
    matches!(*self.lock(), GameFollowed::FreeCamera(_))
  }

  /// Returns the view camera at `now` from `read` of `snapshots`, by the follow target.
  pub fn get_camera(
    &self,
    snapshots: &LoopSnapshots<GameFrame>,
    read: &LoopRead<GameFrame>,
    now: Instant,
  ) -> MovementCamera {
    match self.get_followed() {
      GameFollowed::Actor => self.get_actor_camera(snapshots, read),
      GameFollowed::FreeCamera(flight) => flight.get_camera(now),
    }
  }

  /// Returns the view camera at `now` from `snapshots` as the view provider reads it, for a reader on another thread;
  /// `None` before the first loop frame.
  pub fn read_camera(&self, snapshots: &LoopSnapshots<GameFrame>, now: Instant) -> Option<MovementCamera> {
    snapshots.read(now).map(|read| self.get_camera(snapshots, &read, now))
  }

  /// Returns the actor eyes at `now` from `snapshots` as the view provider would draw them; `None` before the first
  /// loop frame.
  pub fn read_actor_camera(&self, snapshots: &LoopSnapshots<GameFrame>, now: Instant) -> Option<MovementCamera> {
    snapshots.read(now).map(|read| self.get_actor_camera(snapshots, &read))
  }

  /// Returns the actor eyes from `read` of `snapshots`, facing the current look without delay. The position is
  /// interpolated a tick behind between the two latest ticks, so motion changes within a tick are drawn as they
  /// happened. It holds at the latest tick when the next is late, after a teleport between the two, and while the loop
  /// stands still.
  pub fn get_actor_camera(&self, snapshots: &LoopSnapshots<GameFrame>, read: &LoopRead<GameFrame>) -> MovementCamera {
    let previous: &GameFrame = &read.previous.state;
    let latest: &GameFrame = &read.latest.state;
    let position: Vec3 = if snapshots.is_paused() || !latest.is_moved_on_from(previous) {
      latest.camera.position
    } else {
      previous.camera.position.lerp(latest.camera.position, read.alpha)
    };

    MovementCamera::facing(position, self.look.get())
  }

  /// Returns the actor feet at the `latest` tick, where the developer tools mark the model-less actor while the view
  /// follows something else.
  pub fn get_actor_feet(latest: &LoopFrame<GameFrame>) -> Vec3 {
    latest.state.feet
  }

  /// Returns the free camera flight as last changed; `None` while the view follows anything else.
  pub fn get_free_flight(&self) -> Option<GameFreeFlight> {
    self.get_followed().get_flight().copied()
  }

  /// Makes the view follow a free camera starting at `camera` at `now`; returns whether it started, false when one
  /// already flies.
  pub(crate) fn follow_free(&self, camera: MovementCamera, now: Instant) -> bool {
    let mut followed: MutexGuard<'_, GameFollowed> = self.lock();

    if matches!(*followed, GameFollowed::FreeCamera(_)) {
      return false;
    }

    *followed = GameFollowed::FreeCamera(GameFreeFlight::new(camera, now));

    true
  }

  /// Places the free camera at `camera` at `now` and follows it, starting one when none flies.
  pub(crate) fn stand_free(&self, camera: MovementCamera, now: Instant) {
    let mut followed: MutexGuard<'_, GameFollowed> = self.lock();

    match &mut *followed {
      GameFollowed::FreeCamera(flight) => flight.stand(camera, now),
      GameFollowed::Actor => *followed = GameFollowed::FreeCamera(GameFreeFlight::new(camera, now)),
    }
  }

  /// Makes the view follow the actor again; returns whether it followed something else. The next frame is computed
  /// afresh from the latest tick and the look.
  pub(crate) fn follow_actor(&self) -> bool {
    std::mem::take(&mut *self.lock()) != GameFollowed::Actor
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
    let mut followed: MutexGuard<'_, GameFollowed> = self.lock();

    if let GameFollowed::FreeCamera(flight) = &mut *followed {
      act(flight);
    }
  }

  fn lock(&self) -> MutexGuard<'_, GameFollowed> {
    self.followed.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
