use crate::schema::definition_schema::DefinitionSchema;
use crate::schema::definition_value_type::DefinitionValueType;

/// Written form of a field.
#[derive(Clone, Copy, Debug)]
pub enum DefinitionShape {
  /// One value: `rate = 570`.
  Value(DefinitionValueType),
  /// Values split by commas: `modes = single, automatic`.
  List(DefinitionValueType),
  /// Fields under the field's name: `fire.rate = 570`. The schema is a function, since a part may hold itself in a
  /// list.
  Part(fn() -> &'static DefinitionSchema),
  /// List of parts numbered from 1: `changes.1.amount = 0.5`.
  Records(fn() -> &'static DefinitionSchema),
}

impl DefinitionShape {
  /// Returns whether `left` and `right` read into the same value; always false for parts and records.
  pub(crate) fn is_same(&self, left: &str, right: &str) -> bool {
    match self {
      Self::Value(value) => value.is_same(left, right),
      Self::List(_) => left == right,
      Self::Part(_) | Self::Records(_) => false,
    }
  }
}
