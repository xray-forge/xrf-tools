use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::perception::creature_perception_definition::CreaturePerceptionDefinition;

/// A creature that may hear the tick's sounds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Listener<'a> {
  pub(crate) id: ObjectId,
  /// Where it stands in engine space.
  pub(crate) position: Vec3,
  /// How it hears, and how much it remembers.
  pub(crate) perception: &'a CreaturePerceptionDefinition,
}
