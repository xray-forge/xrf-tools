use xrf_game_contract::{MovementInputState, ViewState};
use xrf_game_loop::LoopFrame;
use xrf_game_movement::{MovementCamera, MovementMode, WalkPace, WalkStance};
use xrf_game_objects::{ObjectId, ObjectTeleports, TeleportKind};
use xrf_math::glam::Vec3;
use xrf_physics::GroundState;

use crate::state::game_hand_frame::GameHandFrame;
use crate::state::game_pose::GamePose;
use crate::time::game_clock::GameClock;

/// Shared sample of the game state for presentation after a tick: player camera and teleports, held actor input,
/// feet position, movement mode and walking state, day time, online object poses in id order so two frames blend in one
/// pass, and the firearm in the player's hands. It holds what moves every tick; what the HUD and the player's windows
/// show is subscribed to (`GameLoop::subscribe` with the state's model reads), one-off happenings are events
/// (`GameEvent`), and tool queries run between ticks. Frames are never digested; recording digests read the state
/// itself.
#[derive(Clone, Debug, PartialEq)]
pub struct GameFrame {
  /// Player camera after the tick: the walking actor's upright eye, or the flying camera, facing the presented heading
  /// turned by `view`.
  pub camera: MovementCamera,
  /// The player's look past the presented heading, as recoil kicked it, which presentation turns its control rotation
  /// by where it draws the eye.
  pub view: ViewState,
  /// The player's teleports (a pose, a level entered) since the game began, and how many were cuts, from the registry.
  /// A change between two frames means the camera was placed, not moved (`find_teleport`).
  pub teleports: ObjectTeleports,
  /// Actor input held after the tick as the loop took it, which presentation reads to decide releases.
  pub held: MovementInputState,
  /// Actor feet in engine space: under the eye while walking, at the camera in flight.
  pub feet: Vec3,
  /// Movement mode after the tick: flying (noclip) or walking.
  pub mode: MovementMode,
  /// Walking stance after the tick; standing and meaningless in flight.
  pub stance: WalkStance,
  /// Torso roll of the walking actor's lean in radians, right positive, which presentation leans the view by; zero in
  /// flight.
  pub lean: f32,
  /// Control acceleration the walking actor's keys pushed with in m/s² (`WalkState::control`), which sets the camera's
  /// move effects; zero in flight.
  pub control: f32,
  /// Walking gait at the tick; `None` in flight and before the first walking step.
  pub gait: Option<WalkPace>,
  /// Whether the player limps, unable to run for its stamina or its health (`IsLimping`).
  pub is_limping: bool,
  /// Ground under the walking actor after the tick, per physics; `None` in flight or when physics could not tell.
  pub ground: Option<GroundState>,
  /// Game seconds since midnight.
  pub time_of_day: f32,
  /// Game milliseconds since the game began, never wrapping with the day.
  pub elapsed: u64,
  /// Game milliseconds the clock runs in a tick. More than its ticks' worth between two frames means the clock was set
  /// ahead, not run (`is_clock_set`).
  pub elapsed_per_tick: u64,
  /// Game seconds per simulated second.
  pub time_factor: f32,
  /// Poses of every online object, by id.
  pub poses: Vec<GamePose>,
  /// Levels the game entered before the played one (`GameLevelState::entered`): a change between two frames means the
  /// loop entered a level, which presentation then shows.
  pub level_entered: u32,
  /// Game graph level played; `None` when the graph has no vertices on it.
  pub graph_level: Option<u8>,
  /// Player object, the creature presentation's keys and windows act for.
  pub player: ObjectId,
  /// The firearm drawn, its motion and dispersion; `None` with empty hands or another item in them.
  pub hand: Option<GameHandFrame>,
}

impl GameFrame {
  /// Returns the time of day `alpha` of the way from `previous` to `latest`, wrapping forward across midnight; the
  /// latest's where the clock was set between them, as the hours it was set past are none to show.
  pub fn blend_time_of_day(previous: &LoopFrame<Self>, latest: &LoopFrame<Self>, alpha: f32) -> f32 {
    let (from, to): (f32, f32) = (previous.state.time_of_day, latest.state.time_of_day);

    if Self::is_clock_set(previous, latest) {
      return to;
    }

    (from + (to - from).rem_euclid(GameClock::DAY) * alpha).rem_euclid(GameClock::DAY)
  }

  /// Returns whether the game's clock was set between `previous` and `latest`, by a load or an advance to another time
  /// of day, rather than run there by the ticks between them.
  fn is_clock_set(previous: &LoopFrame<Self>, latest: &LoopFrame<Self>) -> bool {
    let ran: u64 = latest.tick.saturating_sub(previous.tick) * latest.state.elapsed_per_tick;

    latest.is_restored_since(previous) || latest.state.elapsed.saturating_sub(previous.state.elapsed) > ran
  }

  /// Returns the strongest jump of the player's camera between `previous` and `latest`, however far apart: a cut
  /// across a load, else the strongest teleport the registry counted between them; `None` when it only moved, so it
  /// may be drawn in between.
  pub fn find_teleport(previous: &LoopFrame<Self>, latest: &LoopFrame<Self>) -> Option<TeleportKind> {
    match latest.is_restored_since(previous) {
      true => Some(TeleportKind::Cut),
      false => latest.state.teleports.find_kind_since(&previous.state.teleports),
    }
  }
}
