use crate::read::definition_field::DefinitionField;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_bounds::DefinitionBounds;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;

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

  /// Checks that each number of `text`, a value or a list of them, is within the field's bounds as written and as
  /// stored: a number too small for an `f32` is stored as 0.
  ///
  /// # Errors
  ///
  /// Returns the text and the allowed range, phrased with the field as its subject.
  pub(crate) fn check_bounds(&self, text: &str) -> Result<(), String> {
    if self.bounds == DefinitionBounds::UNBOUNDED {
      return Ok(());
    }

    let refuse = |stored: String| -> Result<(), String> {
      let unit: String = self.unit.map(|unit| format!(" {unit}")).unwrap_or_default();

      Err(format!("is {text}{stored}, and takes a number {}{unit}", self.bounds))
    };

    // Each number of a vector is checked.
    for number in text.split(',').map(str::trim) {
      if !number.parse().is_ok_and(|number| self.bounds.contains(number)) {
        return refuse(String::new());
      }

      // A whole number is stored as it is written.
      if let Ok(stored) = number.parse::<f32>()
        && !self.shape.is_whole()
        && !self.bounds.contains_stored(stored)
      {
        return refuse(format!(", which is stored as {stored}"));
      }
    }

    Ok(())
  }

  /// Returns whether the field must be written: a value with no default, or a part holding such a field.
  pub fn is_required(&self) -> bool {
    self.presence == DefinitionPresence::Required
      && match self.shape {
        DefinitionShape::Part(part) => part().is_required(),
        _ => true,
      }
  }
}
