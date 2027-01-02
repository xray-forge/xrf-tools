use crate::schema::definition_schema::DefinitionSchema;
use crate::schema::definition_value_type::DefinitionValueType;

/// Written form of a field.
#[derive(Clone, Copy, Debug)]
pub enum DefinitionShape {
  /// One value: `rate = 570`.
  Value(DefinitionValueType),
  /// Values split by commas: `modes = single, automatic`, or `modes = [single, automatic]`.
  List(DefinitionValueType),
  /// Fields under the field's name: `fire.rate = 570`. The schema is a function, since a part may hold itself in a
  /// list.
  Part(fn() -> &'static DefinitionSchema),
  /// List of parts numbered from 1: `changes.1.amount = 0.5`, or `changes.1 = { amount = 0.5 }`.
  Records(fn() -> &'static DefinitionSchema),
  /// Parts under names of their own: `states.closed.final = true`, or `states.closed = { final = true }`.
  Map(fn() -> &'static DefinitionSchema),
  /// Parts as [`Self::Map`] holds, whose order counts: that in which they are written, a later layer's last.
  OrderedMap(fn() -> &'static DefinitionSchema),
  /// Values under names of their own: `fields.scanner = actor`.
  NamedValues(DefinitionValueType),
  /// Values under the names of definitions of `kind`: `protection.burn = 0.1`.
  ReferenceValues {
    kind: &'static str,
    value: DefinitionValueType,
  },
}

impl DefinitionShape {
  /// Returns whether the field holds whole numbers alone.
  pub(crate) fn is_whole(&self) -> bool {
    matches!(
      self,
      Self::Value(DefinitionValueType::Number(number))
        | Self::List(DefinitionValueType::Number(number))
        | Self::NamedValues(DefinitionValueType::Number(number))
        | Self::ReferenceValues {
          value: DefinitionValueType::Number(number),
          ..
        } if number.is_whole()
    )
  }

  /// Returns whether the field's own values are entities.
  pub(crate) fn holds_entities(&self) -> bool {
    matches!(
      self,
      Self::Value(DefinitionValueType::Entity)
        | Self::List(DefinitionValueType::Entity)
        | Self::NamedValues(DefinitionValueType::Entity)
        | Self::ReferenceValues {
          value: DefinitionValueType::Entity,
          ..
        }
    )
  }

  /// Returns the schema of the part, or of each part, that the field holds, `None` for values.
  pub fn get_part(&self) -> Option<&'static DefinitionSchema> {
    match self {
      Self::Part(part) | Self::Records(part) | Self::Map(part) | Self::OrderedMap(part) => Some(part()),
      Self::Value(_) | Self::List(_) | Self::NamedValues(_) | Self::ReferenceValues { .. } => None,
    }
  }

  /// Returns whether the field holds parts, which may stand under headers of their own.
  pub(crate) fn holds_parts(&self) -> bool {
    match self {
      Self::Value(_) | Self::List(_) => false,
      Self::Part(_)
      | Self::Records(_)
      | Self::Map(_)
      | Self::OrderedMap(_)
      | Self::NamedValues(_)
      | Self::ReferenceValues { .. } => true,
    }
  }

  /// Returns whether the field takes values split by commas, so it may stand in square brackets.
  pub(crate) fn is_split(&self) -> bool {
    matches!(self, Self::List(_) | Self::Value(DefinitionValueType::Vector))
  }

  /// Returns whether `left` and `right` read into the same value; always false for parts.
  pub(crate) fn is_same(&self, left: &str, right: &str) -> bool {
    match self {
      Self::Value(value) => value.is_same(left, right),
      Self::List(_) | Self::NamedValues(_) | Self::ReferenceValues { .. } => left == right,
      Self::Part(_) | Self::Records(_) | Self::Map(_) | Self::OrderedMap(_) => false,
    }
  }
}
