use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_registry::AttributeRegistry;
use crate::creature::creature_attributes::CreatureAttributes;

/// One creature's current attribute values as a system reads them: its row's modifiers over the base each reader
/// gives, held to each attribute's range. A creature without a row reads every base unchanged and every stored
/// attribute at its default.
#[derive(Clone, Copy, Debug)]
pub struct AttributeValues<'a> {
  registry: &'a AttributeRegistry,
  row: Option<&'a CreatureAttributes>,
}

impl<'a> AttributeValues<'a> {
  /// Reads `row` by `registry`.
  pub fn new(registry: &'a AttributeRegistry, row: Option<&'a CreatureAttributes>) -> Self {
    Self { registry, row }
  }

  /// Returns the current value of `attribute` over `base`, the reader's configured value.
  pub fn get_current(&self, attribute: AttributeId, base: f32) -> f32 {
    let value: f32 = self
      .row
      .and_then(|row| row.get_aggregate(attribute))
      .map_or(base, |aggregate| aggregate.apply(base));

    self
      .registry
      .get(attribute)
      .map_or(value, |definition| definition.range.clamp(value))
  }

  /// Returns the current value of stored `attribute` over the base the row keeps; 0 for one not stored.
  pub fn get_value(&self, attribute: AttributeId) -> f32 {
    let base: Option<f32> = match self.row {
      Some(row) => row.get_base(attribute, self.registry),
      None => CreatureAttributes::default().get_base(attribute, self.registry),
    };

    base.map_or(0.0, |base| self.get_current(attribute, base))
  }
}
