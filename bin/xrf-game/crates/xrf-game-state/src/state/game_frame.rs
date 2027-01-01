use xrf_game_contract::{MovementInputState, ViewState};
use xrf_game_graph::LevelId;
use xrf_game_loop::LoopFrame;
use xrf_game_movement::{MovementCamera, MovementMode, WalkPace, WalkStance};
use xrf_game_objects::{ObjectId, ObjectTeleports, TeleportKind};
use xrf_math::glam::Vec3;
use xrf_physics::GroundState;

use crate::state::game_flight::GameFlight;
use crate::state::game_hand_frame::GameHandFrame;
use crate::state::game_pose::GamePose;
use crate::time::game_clock::GameClock;

/// Sample of the game state after a tick, shared with presentation.
///
/// It holds only what moves every tick. The HUD and the player's windows subscribe to models (`GameLoop::subscribe`),
/// one-off happenings are events (`GameEvent`), and tool queries run between ticks. Frames are never digested.
#[derive(Clone, Debug, PartialEq)]
pub struct GameFrame {
  /// Player camera after the tick: the walking actor's upright eye or the flying camera, facing the presented heading
  /// turned by `view`.
  pub camera: MovementCamera,
  /// Turn of the player's look from the presented heading, caused by recoil. Presentation adds it to its control
  /// rotation when it draws.
  pub view: ViewState,
  /// Teleports of the player since the game began (a pose, a level change), and how many were cuts. A change between
  /// two frames means the camera was placed, not moved (`find_teleport`).
  pub teleports: ObjectTeleports,
  /// Actor input held after the tick, which presentation reads to decide releases.
  pub held: MovementInputState,
  /// Actor feet in engine space: under the eye while walking, at the camera in flight.
  pub feet: Vec3,
  /// Movement mode after the tick: flying (noclip) or walking.
  pub mode: MovementMode,
  /// Walking stance after the tick; standing and meaningless in flight.
  pub stance: WalkStance,
  /// Torso roll of the walking actor's lean in radians, positive to the right, which leans the view; zero in flight.
  pub lean: f32,
  /// Control acceleration from the walking actor's keys in m/s² (`WalkState::control`), which drives the camera's move
  /// effects; zero in flight.
  pub control: f32,
  /// Walking gait of the tick; `None` in flight and before the first walking step.
  pub gait: Option<WalkPace>,
  /// Whether the player limps and cannot run, because of its stamina or health (`IsLimping`).
  pub is_limping: bool,
  /// Ground under the walking actor; `None` in flight or when physics could not tell.
  pub ground: Option<GroundState>,
  /// Game seconds since midnight.
  pub time_of_day: f32,
  /// Game milliseconds since the game began, never wrapping with the day.
  pub elapsed: u64,
  /// Game milliseconds per tick. If `elapsed` grew by more than this between two frames, the clock was set ahead
  /// (`is_clock_set`).
  pub elapsed_per_tick: u64,
  /// Game seconds per simulated second.
  pub time_factor: f32,
  /// Poses of every online object that nothing holds, in id order, so two frames blend in one pass. What is held is
  /// drawn by who has it in hand, if at all.
  pub poses: Vec<GamePose>,
  /// Projectiles of the level that do not lie still, in id order.
  pub flights: Vec<GameFlight>,
  /// Number of levels entered before the played one (`GameLevelState::entered`). A change between two frames makes
  /// presentation show the new level.
  pub level_entered: u32,
  /// Game graph level played; `None` when the graph has no vertices on it.
  pub graph_level: Option<LevelId>,
  /// Player object, controlled by presentation's keys and windows.
  pub player: ObjectId,
  /// Drawn weapon with its motion and dispersion; `None` with empty hands or another item in them.
  pub hand: Option<GameHandFrame>,
}

impl GameFrame {
  /// Returns the time of day `alpha` of the way from `previous` to `latest`, wrapping forward across midnight. If the
  /// clock was set between them, returns the latest time.
  pub fn blend_time_of_day(previous: &LoopFrame<Self>, latest: &LoopFrame<Self>, alpha: f32) -> f32 {
    let (from, to): (f32, f32) = (previous.state.time_of_day, latest.state.time_of_day);

    if Self::is_clock_set(previous, latest) {
      return to;
    }

    (from + (to - from).rem_euclid(GameClock::DAY) * alpha).rem_euclid(GameClock::DAY)
  }

  /// Returns whether a load or an advance set the game clock between `previous` and `latest`, rather than the ticks
  /// running it there.
  fn is_clock_set(previous: &LoopFrame<Self>, latest: &LoopFrame<Self>) -> bool {
    let ran: u64 = latest.tick.saturating_sub(previous.tick) * latest.state.elapsed_per_tick;

    latest.is_restored_since(previous) || latest.state.elapsed.saturating_sub(previous.state.elapsed) > ran
  }

  /// Returns the strongest camera jump between `previous` and `latest`: a cut across a load, or else the strongest
  /// teleport counted between them. `None` when the camera only moved and may be interpolated.
  pub fn find_teleport(previous: &LoopFrame<Self>, latest: &LoopFrame<Self>) -> Option<TeleportKind> {
    match latest.is_restored_since(previous) {
      true => Some(TeleportKind::Cut),
      false => latest.state.teleports.find_kind_since(&previous.state.teleports),
    }
  }
}
