use std::fmt::{self, Debug, Formatter};

use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::attribute::attribute_registry::AttributeRegistry;
use crate::creature::attribute_values::AttributeValues;
use crate::creature::creature_attributes::CreatureAttributes;
use crate::source::attribute_source::AttributeSource;

/// Attributes of a game with the sources of standing modifiers on them, for the systems that read current values.
#[derive(Clone, Copy)]
pub struct AttributeSources<'a> {
  registry: &'a AttributeRegistry,
  sources: &'a [&'a dyn AttributeSource],
}

impl<'a> AttributeSources<'a> {
  /// Creates the reader of the attributes in `registry` with `sources`, whose sums apply in that order.
  pub const fn new(registry: &'a AttributeRegistry, sources: &'a [&'a dyn AttributeSource]) -> Self {
    Self { registry, sources }
  }

  pub const fn get_registry(&self) -> &'a AttributeRegistry {
    self.registry
  }

  /// Returns the values of `creature`, whose attribute row is `row`.
  pub fn read(
    &self,
    objects: &'a ObjectRegistry,
    creature: ObjectId,
    row: Option<&'a CreatureAttributes>,
  ) -> AttributeValues<'a> {
    AttributeValues::new(self.registry, row).with_sources(self.sources, objects, creature)
  }
}

impl Debug for AttributeSources<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("AttributeSources")
      .field("sources", &self.sources.len())
      .finish_non_exhaustive()
  }
}
