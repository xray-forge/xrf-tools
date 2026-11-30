use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_game_loop::{LoopFeed, LoopFrame, LoopRead};
use xrf_game_movement::{MovementCamera, MovementInputKind};
use xrf_math::glam::Vec3;

use crate::input::game_look::GameLook;
use crate::state::game_frame::GameFrame;
use crate::view::game_followed::GameFollowed;
use crate::view::game_free_flight::GameFreeFlight;

/// The one owner of what the view follows (`GameFollowed`), presentation's and shared like the look: the main thread
/// changes it (a console line, the player's layer while a free camera flies, the bridge's pose), and the render
/// thread's feed asks it for each frame's camera. Whatever needs where the camera is (what streams, the listener, a
/// pick, the readout, the bridge) reads it here, never the actor's camera by name; who the player controls stays the
/// loop's. The actor's camera is drawn between the two latest ticks unless the camera was stood at its place between
/// them, which the frames' placement counts tell.
#[derive(Debug, Default)]
pub struct GameViewpoint {
  /// Which way the actor looks, which presentation turns and the actor's view faces.
  look: Arc<GameLook>,
  followed: Mutex<GameFollowed>,
}

impl GameViewpoint {
  /// Which way the actor looks.
  pub fn get_look(&self) -> &Arc<GameLook> {
    &self.look
  }

  /// What the view follows now.
  pub fn get_followed(&self) -> GameFollowed {
    *self.lock()
  }

  /// Whether the view follows the free camera.
  pub fn is_free(&self) -> bool {
    matches!(*self.lock(), GameFollowed::FreeCamera(_))
  }

  /// The camera the view is drawn through at `now`, `read` from `feed`: the followed kind's.
  pub fn get_camera(&self, feed: &LoopFeed<GameFrame>, read: &LoopRead<GameFrame>, now: Instant) -> MovementCamera {
    match self.get_followed() {
      GameFollowed::Actor => self.get_actor_camera(feed, read),
      GameFollowed::FreeCamera(flight) => flight.get_camera(now),
    }
  }

  /// The camera the view is drawn through at `now`, read from `feed` as the render thread's feed reads it, for a reader
  /// on another thread; none before the loop's first frame.
  pub fn read_camera(&self, feed: &LoopFeed<GameFrame>, now: Instant) -> Option<MovementCamera> {
    feed.read(now).map(|read| self.get_camera(feed, &read, now))
  }

  /// The actor's eyes at `now`, read from `feed` as the render thread's feed would draw them; none before the loop's
  /// first frame.
  pub fn read_actor_camera(&self, feed: &LoopFeed<GameFrame>, now: Instant) -> Option<MovementCamera> {
    feed.read(now).map(|read| self.get_actor_camera(feed, &read))
  }

  /// The actor's eyes as `read` from `feed` stands them, facing as the look faces now, with no delay. The position is
  /// drawn a tick behind, between the two latest ticks by how far the frame's instant lies between theirs, as the day
  /// is, so a change of motion within one tick (a step up, a landing, a wall met) is drawn as it happened rather than
  /// carried past where the actor stands. It holds at the latest tick where the next is late (a stall, nothing guessed
  /// past it), where the camera was stood somewhere between the two (a pose or a level entered draws there at once,
  /// never a sweep across the level), and while the loop stands still.
  pub fn get_actor_camera(&self, feed: &LoopFeed<GameFrame>, read: &LoopRead<GameFrame>) -> MovementCamera {
    let previous: &GameFrame = &read.previous.state;
    let latest: &GameFrame = &read.latest.state;
    let position: Vec3 = if feed.is_paused() || !latest.is_moved_on_from(previous) {
      latest.camera.position
    } else {
      previous.camera.position.lerp(latest.camera.position, read.alpha)
    };

    MovementCamera::facing(position, self.look.get())
  }

  /// Where the actor's feet stand at the `latest` tick, apart from whichever camera the view follows: where the
  /// developer's tools mark the actor, which has no model, while the view follows anything else.
  pub fn get_actor_feet(latest: &LoopFrame<GameFrame>) -> Vec3 {
    latest.state.feet
  }

  /// The free camera's flight as it last changed, which says where it stands at any instant; none while the view
  /// follows anything else.
  pub fn get_free_flight(&self) -> Option<GameFreeFlight> {
    self.get_followed().get_flight().copied()
  }

  /// Has the view follow a free camera starting at `camera` at `now`, answering whether it started: not where one
  /// already flies, which flies on.
  pub(crate) fn follow_free(&self, camera: MovementCamera, now: Instant) -> bool {
    let mut followed: MutexGuard<'_, GameFollowed> = self.lock();

    if matches!(*followed, GameFollowed::FreeCamera(_)) {
      return false;
    }

    *followed = GameFollowed::FreeCamera(GameFreeFlight::new(camera, now));

    true
  }

  /// Stands the free camera at `camera` at `now`, the view following it from there, started where none flies.
  #[cfg(feature = "mcp")]
  pub(crate) fn stand_free(&self, camera: MovementCamera, now: Instant) {
    let mut followed: MutexGuard<'_, GameFollowed> = self.lock();

    match &mut *followed {
      GameFollowed::FreeCamera(flight) => flight.stand(camera, now),
      GameFollowed::Actor => *followed = GameFollowed::FreeCamera(GameFreeFlight::new(camera, now)),
    }
  }

  /// Has the view follow the actor again, answering whether it followed anything else: its next frame is the actor's
  /// view computed afresh from the latest tick and the look, which no flight turned.
  pub(crate) fn follow_actor(&self) -> bool {
    std::mem::take(&mut *self.lock()) != GameFollowed::Actor
  }

  /// Turns the free camera by the mouse's counts at `sensitivity` radians a count at `now`; nothing where none flies.
  pub(crate) fn turn_free(&self, dx: f32, dy: f32, sensitivity: f32, now: Instant) {
    self.with_flight(|flight| flight.turn(dx, dy, sensitivity, now));
  }

  /// Has the free camera take a key bound to movement pressed or let go, or every key let go, at `now`; nothing where
  /// none flies.
  pub(crate) fn press_free(&self, kind: MovementInputKind, now: Instant) {
    self.with_flight(|flight| flight.press(kind, now));
  }

  /// Scales the free camera's speed by the wheel's `notches` at `now`; nothing where none flies.
  pub(crate) fn scale_free_speed(&self, notches: f32, now: Instant) {
    self.with_flight(|flight| flight.scale_speed(notches, now));
  }

  /// Runs `act` on the free camera's flight, where one flies.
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
