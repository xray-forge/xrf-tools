use xrf_game_movement::{MovementCamera, MovementInputState, MovementMode, WalkPace, WalkStance};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsGround;

use crate::state::game_pose::GamePose;
use crate::time::game_clock::GameClock;

/// What presentation samples of the game's state after a tick, shared rather than copied: the player's camera and how
/// many times it was stood somewhere, which tells presentation whether the camera moved to its place over the tick or
/// was stood there, what the actor holds as the loop took it, where the actor's feet stand, which presentation reads
/// apart from the camera while the view follows another, how the player moves (its mode, a walking actor's stance,
/// pace and ground), the game's day, and where every online object stands, in id order so two frames' tables blend in
/// one walk. What happens once is an event (`GameEvent`); what a tool asks of the
/// state is a query between ticks, never a field here. A frame is never digested: it is presentation's copy, and a
/// recording's digests read the state itself.
#[derive(Clone, Debug, PartialEq)]
pub struct GameFrame {
  /// The player's camera after the tick.
  pub camera: MovementCamera,
  /// How many times the camera was stood somewhere (a pose, a level entered) since the game began, the registry's count
  /// of the player's placements; a count that moved between two frames says the camera was stood at this frame's
  /// place, not moved there.
  pub placements: u64,
  /// What the actor holds after the tick, as the loop took it: the keys every release presentation decides on reads.
  pub held: MovementInputState,
  /// Where the actor's feet stand, in engine space: under the eye while walking, at the camera in flight.
  pub feet: Vec3,
  /// Which way the player moves after the tick: flying through everything (noclip) or walking.
  pub mode: MovementMode,
  /// How the walking actor holds itself after the tick; standing in flight, where it means nothing.
  pub stance: WalkStance,
  /// How the walking actor moved along the ground at the tick, none in flight and before walking first stepped.
  pub pace: Option<WalkPace>,
  /// What the walking actor stands on after the tick, as the physics world tells it; none in flight, and where the
  /// world could not tell it.
  pub ground: Option<PhysicsGround>,
  /// Game seconds since midnight.
  pub time_of_day: f32,
  /// Game milliseconds since the game began, which never wrap as the day does.
  pub elapsed: u64,
  /// Game seconds a simulated second.
  pub time_factor: f32,
  /// Every online object, by id.
  pub poses: Vec<GamePose>,
}

impl GameFrame {
  /// The time of day `alpha` of the way from this frame to `next`, running forward across midnight.
  pub fn blend_time_of_day(&self, next: &Self, alpha: f32) -> f32 {
    let ahead: f32 = (next.time_of_day - self.time_of_day).rem_euclid(GameClock::DAY);

    (self.time_of_day + ahead * alpha).rem_euclid(GameClock::DAY)
  }

  /// Whether this frame's camera reached its place from `previous`'s by moving over the tick between them, so it may be
  /// drawn anywhere on the way: not where it was stood somewhere since (a pose, a level entered).
  pub fn is_moved_on_from(&self, previous: &Self) -> bool {
    self.placements == previous.placements
  }
}
