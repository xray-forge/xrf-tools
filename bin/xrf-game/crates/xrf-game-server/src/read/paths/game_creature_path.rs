use serde::Serialize;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::read::game_id_number::GameIdNumber;
use crate::read::paths::game_creature_path_state::GameCreaturePathState;

/// A creature sent somewhere: who sends it, how it gets on and who is in its way.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameCreaturePath {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  pub name: String,
  /// Its distance from the player.
  pub distance_m: f32,
  /// The goal source moving it: `give way`, `formation` or `patrol`; null while none does, as for one held.
  pub source: Option<&'static str>,
  pub state: GameCreaturePathState,
  /// How fast it moved in the last tick, in the level's plane as the asked speed is, so stairs add nothing.
  pub speed_m_per_s: f32,
  /// How fast it is asked to go.
  pub asked_speed_m_per_s: f32,
  /// Length of the way left; null while only its beginning is known.
  pub left_m: Option<f32>,
  /// Ticks it has not got on for; null unless blocked.
  pub blocked_ticks: Option<u64>,
  /// The creature whose place in the order of who gives way it has while it makes way; null where that is its own,
  /// and while it makes none.
  pub gives_way_to: Option<u64>,
  /// The nearest other creature or player within a step of its body, who is in its way where it is blocked; or null.
  pub beside: Option<u64>,
  pub position_m: [f32; 3],
  pub goal_m: [f32; 3],
  /// Radius of its body.
  pub radius_m: f32,
  /// The way known: where it is, each turn, then the goal where the way is complete.
  #[serde(skip)]
  pub way: Vec<Vec3>,
}
