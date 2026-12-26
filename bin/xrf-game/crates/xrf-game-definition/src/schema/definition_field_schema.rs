use crate::read::definition_field::DefinitionField;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_bounds::DefinitionBounds;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;
use crate::schema::definition_value_type::DefinitionValueType;

/// Field of a definition or of a part of one.
#[derive(Clone, Copy, Debug)]
pub struct DefinitionFieldSchema {
  /// Name in a definition file, the same as the struct field's.
  pub name: &'static str,
  /// Description for a person.
  pub help: &'static str,
  pub shape: DefinitionShape,
  pub presence: DefinitionPresence,
  /// Unit of the number, such as `metres`, for people alone: a number in the wrong unit is not detected.
  pub unit: Option<&'static str>,
  pub bounds: DefinitionBounds,
  /// Checks that a text reads into the field's type, returning the reason it does not.
  check: fn(&str) -> Result<(), String>,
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
      check: T::check_text,
    }
  }

  /// Sets the default `text`, used when the field is left out.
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

  /// Checks that `text` reads into the field's type, within its bounds.
  ///
  /// # Errors
  ///
  /// Returns the reason it does not, phrased with the field as its subject.
  pub(crate) fn check_text(&self, text: &str) -> Result<(), String> {
    (self.check)(text).and_then(|()| self.check_bounds(text))
  }

  /// Checks that each number of `text`, a value or a list of them, is within the field's bounds.
  ///
  /// # Errors
  ///
  /// Returns the text and the allowed range, phrased with the field as its subject.
  pub(crate) fn check_bounds(&self, text: &str) -> Result<(), String> {
    // Compared as `f64`, since the `f32` nearest to 0.1 is above a bound of 0.1. Each number of a vector is checked.
    let is_inside: bool = self.bounds == DefinitionBounds::UNBOUNDED
      || text
        .split(',')
        .all(|number| number.trim().parse().is_ok_and(|number| self.bounds.contains(number)));

    if is_inside {
      Ok(())
    } else {
      let unit: String = self.unit.map(|unit| format!(" {unit}")).unwrap_or_default();

      Err(format!("is {text}, and takes a number {}{unit}", self.bounds))
    }
  }

  /// Returns whether the field must be written: a value with no default, or a part holding such a field.
  pub(crate) fn is_required(&self) -> bool {
    self.presence == DefinitionPresence::Required
      && match self.shape {
        DefinitionShape::Part(part) => part().is_required(),
        _ => true,
      }
  }

  /// Returns a description of one `value` of the field for a person: `number from 0 to 1, in metres`.
  pub(crate) fn describe_value(&self, value: DefinitionValueType) -> String {
    let mut text: String = match value {
      DefinitionValueType::Number | DefinitionValueType::NumberOrChoice(_) => String::from("number"),
      DefinitionValueType::Whole => String::from("whole number"),
      DefinitionValueType::Vector => String::from("three numbers split by commas"),
      DefinitionValueType::Flag => String::from("true or false"),
      DefinitionValueType::Text => String::from("text"),
      DefinitionValueType::Choice(_) => String::from("one word"),
      DefinitionValueType::Reference(kind) => format!("name of {kind}"),
    };

    if self.bounds != DefinitionBounds::UNBOUNDED {
      let each: &str = if value == DefinitionValueType::Vector {
        ", each"
      } else {
        ""
      };

      text.push_str(&format!("{each} {}", self.bounds));
    }

    if let Some(unit) = self.unit {
      text.push_str(&format!(", in {unit}"));
    }

    if let DefinitionValueType::NumberOrChoice(choices) = value {
      for choice in choices {
        text.push_str(&format!(", or {}", choice.name));
      }
    }

    text
  }
}
