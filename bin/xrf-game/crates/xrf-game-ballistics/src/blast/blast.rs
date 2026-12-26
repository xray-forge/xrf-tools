use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Explosion about to go off (`CExplosive::GenExplodeEvent`).
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct Blast {
  /// Section of the exploding object, which selects its [`crate::BlastConfig`].
  pub section: String,
  /// Engine space.
  pub position: Vec3,
  /// Object its hits are credited to (`CExplosive::Initiator`).
  #[archived(required)]
  pub owner: ObjectId,
}
