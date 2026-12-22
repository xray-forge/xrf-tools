use serde::Serialize;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::read::falls::game_creature_fall_state::GameCreatureFallState;
use crate::read::game_id_number::GameIdNumber;

/// A creature off its feet or worn down by hits.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameCreatureFall {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  pub name: String,
  /// Its distance from the player.
  pub distance_m: f32,
  pub state: GameCreatureFallState,
  /// How fast the whole of it goes.
  pub speed_m_per_s: f32,
  /// How long its falling body has hardly moved, which lays it down; null unless it falls.
  pub calm_s: Option<f32>,
  /// How long it has been at rest, getting up or staggering; null while it falls or is only worn.
  pub since_s: Option<f32>,
  /// The motion it gets up or staggers by; null for one that plays none.
  pub motion: Option<String>,
  /// Power of the hits that wore it down; null for one hits never stagger or have not struck.
  pub worn: Option<f32>,
  /// Power at which it staggers; null for one hits never stagger.
  pub stagger_threshold: Option<f32>,
  /// Change of its speed at which a blast knocks it down; null for one of no form.
  pub knockdown_speed_m_per_s: Option<f32>,
  pub position_m: [f32; 3],
  /// Its ragdoll's joints, each part's end at its parent's: none for one on its feet.
  #[serde(skip)]
  pub joints: Vec<[Vec3; 2]>,
}
