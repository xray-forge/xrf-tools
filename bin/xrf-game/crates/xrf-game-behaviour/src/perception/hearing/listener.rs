use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::perception::creature_perception_definition::CreaturePerceptionDefinition;

/// Creature that may hear the tick's sounds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Listener<'a> {
  pub(crate) id: ObjectId,
  /// Position in engine space.
  pub(crate) position: Vec3,
  /// Hearing and memory limits.
  pub(crate) perception: &'a CreaturePerceptionDefinition,
}
