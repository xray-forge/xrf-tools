use serde::Serialize;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::read::falls::game_creature_fall_state::GameCreatureFallState;
use crate::read::game_id_number::GameIdNumber;

/// Creature off its feet or worn down by hits.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameCreatureFall {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  pub name: String,
  /// Distance from the player, in metres.
  pub distance_m: f32,
  pub state: GameCreatureFallState,
  /// Speed of the whole creature.
  pub speed_m_per_s: f32,
  /// Time the falling body has hardly moved, which ends its fall; null unless it falls.
  pub calm_s: Option<f32>,
  /// Time since it came to rest or began to get up; null otherwise.
  pub since_s: Option<f32>,
  /// Motion of getting up or staggering; null when none plays.
  pub motion: Option<String>,
  /// Power of the hits that wore it down; null when hits never stagger it or none struck.
  pub worn: Option<f32>,
  /// Power at which it staggers; null when hits never stagger it.
  pub stagger_threshold: Option<f32>,
  /// Change of speed at which a blast knocks it down; null for a creature without a shape.
  pub knockdown_speed_m_per_s: Option<f32>,
  pub position_m: [f32; 3],
  /// Joints of its ragdoll, each from the parent's position to the part's; empty on its feet.
  #[serde(skip)]
  pub joints: Vec<[Vec3; 2]>,
}
