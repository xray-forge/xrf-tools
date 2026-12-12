use xrf_game_objects::{StateDigest, StateHasher};

use crate::attribute::attribute_base::AttributeBase;
use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_registry::AttributeRegistry;
use crate::creature::stored_attribute::StoredAttribute;
use crate::modifier::attribute_aggregate::AttributeAggregate;

/// A creature's attributes beyond what other systems keep, a row of the world: the base of each stored attribute
/// changed from its default, and the summed modifiers of its active effects on any attribute. Both are kept sorted by
/// attribute, so the row digests the same whatever order they were written in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatureAttributes {
  stored: Vec<StoredAttribute>,
  aggregates: Vec<AttributeAggregate>,
}

impl StateDigest for CreatureAttributes {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { stored, aggregates } = self;

    stored.digest(hasher);
    aggregates.digest(hasher);
  }
}

impl CreatureAttributes {
  /// Returns the base of stored `attribute` as kept, its default where never written; `None` for an attribute not
  /// stored or of another registry.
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

  /// Sets the base of stored `attribute` to `value` held to its range and returns what it was set to; `None`, writing
  /// nothing, for an attribute not stored.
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

  /// Adds `delta` to the base of stored `attribute`, held to its range, and returns the new base; `None` for an
  /// attribute not stored.
  pub fn change_base(&mut self, attribute: AttributeId, delta: f32, registry: &AttributeRegistry) -> Option<f32> {
    let base: f32 = self.get_base(attribute, registry)?;

    self.set_base(attribute, base + delta, registry)
  }

  /// Returns the summed modifiers on `attribute`; `None` where no active effect modifies it.
  pub fn get_aggregate(&self, attribute: AttributeId) -> Option<&AttributeAggregate> {
    self
      .aggregates
      .binary_search_by_key(&attribute, |aggregate| aggregate.attribute)
      .ok()
      .map(|index| &self.aggregates[index])
  }

  /// Replaces every aggregate with `aggregates`, sorted, leaving out those that change nothing.
  pub fn set_aggregates(&mut self, mut aggregates: Vec<AttributeAggregate>) {
    aggregates.retain(|aggregate| *aggregate != AttributeAggregate::new(aggregate.attribute));
    aggregates.sort_by_key(|aggregate| aggregate.attribute);

    self.aggregates = aggregates;
  }

  /// Returns whether the row holds nothing a default row would not.
  pub fn is_default(&self) -> bool {
    self.stored.is_empty() && self.aggregates.is_empty()
  }
}
