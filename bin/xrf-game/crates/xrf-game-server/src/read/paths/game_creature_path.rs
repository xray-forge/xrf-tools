use serde::Serialize;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::read::game_id_number::GameIdNumber;
use crate::read::paths::game_creature_path_state::GameCreaturePathState;

/// Creature on its way to a goal, with its progress.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameCreaturePath {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  pub name: String,
  /// Distance from the player, in metres.
  pub distance_m: f32,
  /// Goal source that moves it: `give way`, `formation` or `patrol`; null when none does, as for a held creature.
  pub source: Option<&'static str>,
  pub state: GameCreaturePathState,
  /// Horizontal speed over the last tick, comparable to the requested one.
  pub speed_m_per_s: f32,
  /// Requested speed.
  pub asked_speed_m_per_s: f32,
  /// Length of the way left; null while only its beginning is known.
  pub left_m: Option<f32>,
  /// Ticks without progress; null unless blocked.
  pub blocked_ticks: Option<u64>,
  /// Creature whose rank it took to give way; null when it kept its own rank or does not give way.
  pub gives_way_to: Option<u64>,
  /// Nearest other creature or player within a step of its body, likely the one that blocks it; null for none.
  pub beside: Option<u64>,
  pub position_m: [f32; 3],
  pub goal_m: [f32; 3],
  /// Radius of the body.
  pub radius_m: f32,
  /// Known way: the current position, each turn, then the goal when the way is complete.
  #[serde(skip)]
  pub way: Vec<Vec3>,
}
