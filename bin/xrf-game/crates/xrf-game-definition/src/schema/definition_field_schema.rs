use crate::read::definition_field::DefinitionField;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_bounds::DefinitionBounds;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;

/// One field a definition or a part of one holds.
#[derive(Clone, Copy, Debug)]
pub struct DefinitionFieldSchema {
  /// The name it is written by, that of the struct's field.
  pub name: &'static str,
  /// What it is, for a person.
  pub help: &'static str,
  pub shape: DefinitionShape,
  pub presence: DefinitionPresence,
  /// What its number counts, such as `metres`: nothing but a person can tell a number in the wrong unit.
  pub unit: Option<&'static str>,
  pub bounds: DefinitionBounds,
}

impl DefinitionFieldSchema {
  /// Describes a field `name` that reads into `T`.
  pub fn new<T: DefinitionField>(name: &'static str, help: &'static str) -> Self {
    Self {
      name,
      help,
      shape: T::describe(),
      presence: T::PRESENCE,
      unit: None,
      bounds: DefinitionBounds::UNBOUNDED,
    }
  }

  /// Gives the field `text` where it is left out.
  #[must_use]
  pub fn with_default<T: DefinitionValue>(self, text: &'static str) -> Self {
    debug_assert!(
      T::parse(text).is_ok(),
      "the default '{text}' of '{}' does not read as its type",
      self.name
    );

    Self {
      presence: DefinitionPresence::Default(text),
      ..self
    }
  }

  #[must_use]
  pub fn with_unit(self, unit: &'static str) -> Self {
    Self {
      unit: Some(unit),
      ..self
    }
  }

  #[must_use]
  pub fn with_bounds(self, bounds: DefinitionBounds) -> Self {
    Self { bounds, ..self }
  }
}
