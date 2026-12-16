use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::perception::sense::Sense;

/// One fact a creature remembers, X-Ray's `CMemoryObject`: who it met, by which sense, when and where. It says nothing
/// of what the creature makes of it; a reader judges its age by the tick.
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct Stimulus {
  /// The creature met, which may have died or been released since.
  #[archived(required)]
  pub subject: ObjectId,
  #[archived(required)]
  pub sense: Sense,
  pub tick: u64,
  /// Where the subject stood at that tick.
  pub position: Vec3,
  /// How strong it was in its sense's own measure: a hit's power as the guards left it, before any armour, or
  /// a sound's share of its volume left at the listener, weighed by the listener's hearing.
  pub strength: f32,
}
