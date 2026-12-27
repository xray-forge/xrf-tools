use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

/// Explosion about to go off (`CExplosive::GenExplodeEvent`).
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct Blast {
  /// Section of the exploding object, which selects its [`crate::BlastConfig`].
  pub section: String,
  /// Engine space.
  pub position: Vec3,
  /// Object its hits are credited to (`CExplosive::Initiator`).
  #[state(required)]
  pub owner: ObjectId,
}
