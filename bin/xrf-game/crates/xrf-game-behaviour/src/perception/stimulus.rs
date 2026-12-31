use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::perception::sense::Sense;

/// Fact a creature remembers, X-Ray's `CMemoryObject`: whom it met, by which sense, when and where.
///
/// It holds no judgement of the subject, and a reader finds its age from the tick.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct Stimulus {
  /// Creature met, which may have died or been released since.
  #[state(required)]
  pub subject: ObjectId,
  #[state(required)]
  pub sense: Sense,
  pub tick: u64,
  /// Position of the subject at that tick; that of the explosion for the sound of one.
  pub position: Vec3,
  /// Strength in the measure of its sense.
  ///
  /// For a hit it is the power left by the guards, before armour. For a sound it is the share of its volume that
  /// reached the listener, weighed by the listener's hearing.
  pub strength: f32,
}
