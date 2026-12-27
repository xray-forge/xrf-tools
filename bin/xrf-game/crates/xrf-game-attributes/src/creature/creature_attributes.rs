use xrf_game_serialization::StateSerialize;

use crate::attribute::attribute_base::AttributeBase;
use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_registry::AttributeRegistry;
use crate::creature::stored_attribute::StoredAttribute;
use crate::modifier::attribute_aggregate::AttributeAggregate;

/// Attributes of a creature that no other system keeps, a row of the world: the changed bases of stored attributes, and
/// the summed modifiers of its effects.
///
/// Both lists are sorted by attribute, so the digest does not depend on the order of writes.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct CreatureAttributes {
  stored: Vec<StoredAttribute>,
  aggregates: Vec<AttributeAggregate>,
}

impl CreatureAttributes {
  /// Returns the base of stored `attribute`, or its default if it was never written. Returns `None` for an attribute
  /// that is not stored or of another registry.
  pub fn get_base(&self, attribute: AttributeId, registry: &AttributeRegistry) -> Option<f32> {
    let AttributeBase::Stored { default } = registry.get(attribute)?.base else {
      return None;
    };

    Some(
      self
        .stored
        .binary_search_by_key(&attribute, |stored| stored.attribute)
        .map_or(default, |index| self.stored[index].value),
    )
  }

  /// Sets the base of stored `attribute` to `value` within its range and returns the new base. For an attribute that is
  /// not stored it writes nothing and returns `None`.
  pub fn set_base(&mut self, attribute: AttributeId, value: f32, registry: &AttributeRegistry) -> Option<f32> {
    let definition = registry.get(attribute)?;

    if !matches!(definition.base, AttributeBase::Stored { .. }) {
      return None;
    }

    let value: f32 = definition.range.clamp(value);

    match self.stored.binary_search_by_key(&attribute, |stored| stored.attribute) {
      Ok(index) => self.stored[index].value = value,
      Err(index) => self.stored.insert(index, StoredAttribute { attribute, value }),
    }

    Some(value)
  }

  /// Adds `delta` to the base of stored `attribute` within its range and returns the new base, or `None` for an
  /// attribute that is not stored.
  pub fn change_base(&mut self, attribute: AttributeId, delta: f32, registry: &AttributeRegistry) -> Option<f32> {
    let base: f32 = self.get_base(attribute, registry)?;

    self.set_base(attribute, base + delta, registry)
  }

  /// Returns the summed modifiers on `attribute`, or `None` where no effect modifies it.
  pub fn get_aggregate(&self, attribute: AttributeId) -> Option<&AttributeAggregate> {
    self
      .aggregates
      .binary_search_by_key(&attribute, |aggregate| aggregate.attribute)
      .ok()
      .map(|index| &self.aggregates[index])
  }

  /// Replaces every aggregate with `aggregates`, sorted and without those that change nothing.
  pub fn set_aggregates(&mut self, mut aggregates: Vec<AttributeAggregate>) {
    aggregates.retain(|aggregate| *aggregate != AttributeAggregate::new(aggregate.attribute));
    aggregates.sort_by_key(|aggregate| aggregate.attribute);

    self.aggregates = aggregates;
  }

  /// Returns whether the row equals a default row.
  pub fn is_default(&self) -> bool {
    self.stored.is_empty() && self.aggregates.is_empty()
  }
}
