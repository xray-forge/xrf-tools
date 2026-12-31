use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

/// Explosion about to go off (`CExplosive::GenExplodeEvent`).
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct Explosion {
  /// Entity of the exploding object, which has its [`ExplosionDefinition`](crate::ExplosionDefinition).
  #[state(required)]
  pub entity: EntityName,
  /// Engine space.
  pub position: Vec3,
  /// Object its hits are credited to (`CExplosive::Initiator`).
  #[state(required)]
  pub owner: ObjectId,
}
