use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// An explosion about to go off (`CExplosive::GenExplodeEvent`): what explodes, where, and whose it is.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct Blast {
  /// The exploding thing's section, which names how it blasts.
  pub section: String,
  /// Engine space.
  pub position: Vec3,
  /// Who its hits are told to come from (`CExplosive::Initiator`).
  #[archived(required)]
  pub owner: ObjectId,
}
