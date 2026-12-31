use std::fmt::{self, Debug, Formatter};

use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_registry::AttributeRegistry;
use crate::creature::creature_attributes::CreatureAttributes;
use crate::modifier::attribute_aggregate::AttributeAggregate;
use crate::source::attribute_source::AttributeSource;
use crate::source::sourced_modifier::SourcedModifier;

/// Current attribute values of one creature: the modifiers of its sources and of its row over each base, limited to the
/// range of the attribute.
///
/// The order of the sums is part of the contract, as it decides the last bit of a value: each source sums its own
/// modifiers from zero, then the sums join the base one after another, those of the sources first and the timed
/// effects' in the row last. All factors apply after the last addition.
///
/// A creature without a row has every stored attribute at its default.
///
/// The sources are summed once, as the values are made, so read all that is needed of a creature from the same ones.
pub struct AttributeValues<'a> {
  registry: &'a AttributeRegistry,
  row: Option<&'a CreatureAttributes>,
  sources: &'a [&'a dyn AttributeSource],
  /// Creature that the sources are asked about; `None` where there are none.
  creature: Option<(&'a ObjectRegistry, ObjectId)>,
  /// Sum of each source on each attribute it modifies, source by source in their order.
  standing: Vec<AttributeAggregate>,
}

impl<'a> AttributeValues<'a> {
  /// Creates the values of `row` by `registry`, without sources of standing modifiers.
  pub fn new(registry: &'a AttributeRegistry, row: Option<&'a CreatureAttributes>) -> Self {
    Self {
      registry,
      row,
      sources: &[],
      creature: None,
      standing: Vec::new(),
    }
  }

  /// Adds the modifiers that `sources` have on `creature`, in their order.
  pub(crate) fn with_sources(
    self,
    sources: &'a [&'a dyn AttributeSource],
    objects: &'a ObjectRegistry,
    creature: ObjectId,
  ) -> Self {
    Self {
      sources,
      creature: Some((objects, creature)),
      standing: Self::sum_sources(sources, objects, creature),
      ..self
    }
  }

  /// Returns the current value of `attribute` over `base`, the configured value of the reader.
  pub fn get_current(&self, attribute: AttributeId, base: f32) -> f32 {
    self.get_joined(&[attribute], base)
  }

  /// Returns the value over `base` that the modifiers of all `attributes` give together, as if they were on one
  /// attribute, limited to the range of the first. Without attributes it is `base`.
  pub fn get_joined(&self, attributes: &[AttributeId], base: f32) -> f32 {
    let Some((first, others)) = attributes.split_first() else {
      return base;
    };
    let value: f32 = self.sum_over(*first, others, base).apply(0.0);

    self
      .registry
      .get(*first)
      .map_or(value, |definition| definition.range.clamp(value))
  }

  /// Returns the current value of stored `attribute` over the base in the row, or 0 for one that is not stored.
  pub fn get_value(&self, attribute: AttributeId) -> f32 {
    self
      .get_base(attribute)
      .map_or(0.0, |base| self.get_current(attribute, base))
  }

  /// Returns the base of stored `attribute` in the row, or `None` for one that is not stored.
  pub fn get_base(&self, attribute: AttributeId) -> Option<f32> {
    match self.row {
      Some(row) => row.get_base(attribute, self.registry),
      None => CreatureAttributes::default().get_base(attribute, self.registry),
    }
  }

  /// Returns whether adding `delta` to the base of stored `attribute` moves it, within its range.
  ///
  /// A system that adds an amount each tick asks this first, so a row at an end of the range is not written.
  pub fn is_base_changed_by(&self, attribute: AttributeId, delta: f32) -> bool {
    let Some(definition) = self.registry.get(attribute) else {
      return false;
    };

    self
      .get_base(attribute)
      .is_some_and(|base| definition.range.clamp(base + delta) != base)
  }

  /// Returns the sum of every modifier on `attribute`, which changes nothing without any.
  pub fn get_modifiers(&self, attribute: AttributeId) -> AttributeAggregate {
    self.sum_over(attribute, &[], 0.0)
  }

  /// Returns the sum of every modifier on `attributes` as [`get_joined`](Self::get_joined) takes them, under the first
  /// of them, or `None` without attributes.
  pub fn get_joined_modifiers(&self, attributes: &[AttributeId]) -> Option<AttributeAggregate> {
    let (first, others) = attributes.split_first()?;

    Some(self.sum_over(*first, others, 0.0))
  }

  /// Lists the modifiers that the sources have on `attribute`, in the order they are summed. The timed effects of the
  /// row are not among them, as it keeps their sum alone.
  pub fn list_sourced(&self, attribute: AttributeId) -> Vec<SourcedModifier> {
    let mut listed: Vec<SourcedModifier> = Vec::new();

    if let Some((objects, creature)) = self.creature {
      for source in self.sources {
        source.visit_modifiers(objects, creature, &mut |sourced| {
          if sourced.modifier.attribute == attribute {
            listed.push(sourced);
          }
        });
      }
    }

    listed
  }

  /// Returns the sum of `base` and every modifier on `attribute`, then on each of `others`, with the product of the
  /// factors apart.
  fn sum_over(&self, attribute: AttributeId, others: &[AttributeId], base: f32) -> AttributeAggregate {
    let mut total: AttributeAggregate = AttributeAggregate::new(attribute);

    total.add = base;

    for summed in std::iter::once(attribute).chain(others.iter().copied()) {
      for standing in self.standing.iter().filter(|standing| standing.attribute == summed) {
        total.join(standing);
      }

      if let Some(timed) = self.row.and_then(|row| row.get_aggregate(summed)) {
        total.join(timed);
      }
    }

    total
  }

  /// Returns the sum of each of `sources` on each attribute of `creature` that it modifies, source by source.
  fn sum_sources(
    sources: &[&dyn AttributeSource],
    objects: &ObjectRegistry,
    creature: ObjectId,
  ) -> Vec<AttributeAggregate> {
    let mut standing: Vec<AttributeAggregate> = Vec::new();

    for source in sources {
      let first: usize = standing.len();

      source.visit_modifiers(objects, creature, &mut |sourced| {
        let SourcedModifier { modifier, .. } = &sourced;

        if let Some(sum) = standing[first..]
          .iter_mut()
          .find(|sum| sum.attribute == modifier.attribute)
        {
          sum.add_modifier(modifier, 1);
        } else {
          let mut sum: AttributeAggregate = AttributeAggregate::new(modifier.attribute);

          sum.add_modifier(modifier, 1);
          standing.push(sum);
        }
      });
    }

    standing
  }
}

impl Debug for AttributeValues<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("AttributeValues")
      .field("row", &self.row)
      .field("sources", &self.sources.len())
      .field("creature", &self.creature.map(|(_, creature)| creature))
      .finish_non_exhaustive()
  }
}
