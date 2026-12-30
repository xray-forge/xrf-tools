use xrf_game_objects::ObjectId;

use crate::modifier::attribute_modifier::AttributeModifier;

/// Modifier that an object, such as a worn item, has on a creature now, at the strength it has there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SourcedModifier {
  /// Object that gives it.
  pub source: ObjectId,
  pub modifier: AttributeModifier,
}
