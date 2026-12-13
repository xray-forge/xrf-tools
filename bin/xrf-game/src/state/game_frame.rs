use xrf_game_combat::ViewState;
use xrf_game_loop::LoopFrame;
use xrf_game_movement::{MovementCamera, MovementInputState, MovementMode, WalkPace, WalkStance};
use xrf_game_objects::{ObjectId, ObjectTeleports, TeleportKind};
use xrf_math::glam::Vec3;
use xrf_physics::GroundState;

use crate::state::game_condition_frame::GameConditionFrame;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_look_target::GameLookTarget;
use crate::state::game_pose::GamePose;
use crate::state::game_search_frame::GameSearchFrame;
use crate::state::game_weapon_frame::GameWeaponFrame;
use crate::time::game_clock::GameClock;

/// Shared sample of the game state for presentation after a tick: player camera and teleports, held actor input,
/// feet position, movement mode and walking state, day time, and online object poses in id order so two frames blend in
/// one pass. One-off happenings are events (`GameEvent`), and tool queries run between ticks. Frames are never
/// digested; recording digests read the state itself.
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
  /// Ground under the walking actor after the tick, per physics; `None` in flight or when physics could not tell.
  pub ground: Option<GroundState>,
  /// Game seconds since midnight.
  pub time_of_day: f32,
  /// Game milliseconds since the game began, never wrapping with the day.
  pub elapsed: u64,
  /// Game seconds per simulated second.
  pub time_factor: f32,
  /// Poses of every online object, by id.
  pub poses: Vec<GamePose>,
  /// Levels the game entered before the played one (`GameLevelState::entered`): a change between two frames means the
  /// loop entered a level, which presentation then shows.
  pub level_entered: u32,
  /// Game graph level played; `None` when the graph has no vertices on it.
  pub graph_level: Option<u8>,
  /// Player object, the owner the use and drop keys act for.
  pub player: ObjectId,
  /// Item in the player's active slot, which the drop key drops; `None` with empty hands.
  pub active_item: Option<ObjectId>,
  /// The firearm drawn; `None` with empty hands or another item in them.
  pub weapon: Option<GameWeaponFrame>,
  /// The player's condition, for the HUD's bars; `None` while the player is no creature.
  pub condition: Option<GameConditionFrame>,
  /// The player's inventory, for its window and the HUD's quick slots.
  pub inventory: GameInventoryFrame,
  /// Holders the player may search now, for the use key and the search window, which closes once its holder leaves.
  pub searchable: Vec<GameSearchFrame>,
  /// What the player looks at, which its use key takes or searches, sight tested in the level.
  pub looked_at: Option<GameLookTarget>,
}

impl GameFrame {
  /// Returns the holder `holder` the player may search now; `None` once it is out of reach or refused.
  pub(crate) fn find_searchable(&self, holder: ObjectId) -> Option<&GameSearchFrame> {
    self.searchable.iter().find(|searchable| searchable.holder == holder)
  }

  /// Returns the time of day `alpha` of the way from this frame to `next`, wrapping forward across midnight.
  pub fn blend_time_of_day(&self, next: &Self, alpha: f32) -> f32 {
    let ahead: f32 = (next.time_of_day - self.time_of_day).rem_euclid(GameClock::DAY);

    (self.time_of_day + ahead * alpha).rem_euclid(GameClock::DAY)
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
