use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::attribute::attribute_id::AttributeId;
use crate::modifier::attribute_aggregate::AttributeAggregate;
use crate::source::sourced_modifier::SourcedModifier;

/// Source of standing modifiers on creatures, such as the items they wear.
///
/// A standing modifier is never stored. Its source lists it at each read from rows the world already keeps, so nothing
/// has to be put on or taken off as those rows change.
pub trait AttributeSource {
  /// Calls `visit` with each modifier on `creature` now, in an order that depends on the world alone, since the order
  /// of a sum of floats decides its last bit. It lists none for an offline creature.
  fn visit_modifiers(&self, objects: &ObjectRegistry, creature: ObjectId, visit: &mut dyn FnMut(SourcedModifier));

  /// Returns the sum of the source's modifiers on `attribute` of `creature`, which changes nothing without any.
  fn sum_modifiers(&self, objects: &ObjectRegistry, creature: ObjectId, attribute: AttributeId) -> AttributeAggregate {
    let mut sum: AttributeAggregate = AttributeAggregate::new(attribute);

    self.visit_modifiers(objects, creature, &mut |sourced| {
      if sourced.modifier.attribute == attribute {
        sum.add_modifier(&sourced.modifier, 1);
      }
    });

    sum
  }
}
