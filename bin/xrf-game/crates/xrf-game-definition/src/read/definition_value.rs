use xrf_game_expression::{Condition, ExpressionEntity, ExpressionError, ExpressionScope};
use xrf_math::glam::Vec3;

use crate::schema::definition_value_type::DefinitionValueType;
use crate::tree::definition_key::DefinitionKey;

/// Type read from one text of a definition.
pub trait DefinitionValue: Sized {
  fn describe() -> DefinitionValueType;

  /// Reads `text`, which is already trimmed.
  ///
  /// # Errors
  ///
  /// Returns the reason the text is no such value, phrased with the field as its subject.
  fn parse(text: &str) -> Result<Self, String>;

  /// Reads `text` where conditions may name what is in `scope`, if they may at all. Only a type that names facts or
  /// functions reads otherwise than [`Self::parse`].
  ///
  /// # Errors
  ///
  /// Returns the reason the text is no such value, phrased with the field as its subject.
  fn parse_in(text: &str, _scope: Option<ExpressionScope<'_>>) -> Result<Self, String> {
    Self::parse(text)
  }

  /// Returns the definition this value refers to, if any.
  fn get_reference(&self) -> Option<DefinitionKey> {
    None
  }
}

impl DefinitionValue for f32 {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Number
  }

  fn parse(text: &str) -> Result<Self, String> {
    text
      .parse::<Self>()
      .ok()
      // Rust parses `inf` and `nan` as numbers, and a number past the type's range as infinite.
      .filter(|number: &Self| number.is_finite())
      .ok_or_else(|| format!("'{text}' is no number"))
  }
}

/// Implements [`DefinitionValue`] for unsigned whole number types.
macro_rules! impl_whole_value {
  ($($whole:ty),+) => {
    $(impl DefinitionValue for $whole {
      fn describe() -> DefinitionValueType {
        DefinitionValueType::Whole
      }

      fn parse(text: &str) -> Result<Self, String> {
        text
          .parse()
          .map_err(|_| format!("'{text}' is no whole number from 0 to {}", Self::MAX))
      }
    })+
  };
}

impl_whole_value!(u8, u16, u32);

impl DefinitionValue for i32 {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Integer
  }

  fn parse(text: &str) -> Result<Self, String> {
    text
      .parse()
      .map_err(|_| format!("'{text}' is no whole number from {} to {}", Self::MIN, Self::MAX))
  }
}

/// Commas split the vector's own numbers, so a list of vectors is written as records that each hold one.
impl DefinitionValue for Vec3 {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Vector
  }

  fn parse(text: &str) -> Result<Self, String> {
    let numbers: Vec<f32> = text
      .split(',')
      .map(|number| f32::parse(number.trim()))
      .collect::<Result<_, _>>()?;

    <[f32; 3]>::try_from(numbers)
      .map(Self::from)
      .map_err(|numbers| format!("holds {} numbers, and takes three split by commas", numbers.len()))
  }
}

impl DefinitionValue for bool {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Flag
  }

  fn parse(text: &str) -> Result<Self, String> {
    match text {
      "true" => Ok(true),
      "false" => Ok(false),
      _ => Err(format!("'{text}' is neither 'true' nor 'false'")),
    }
  }
}

impl DefinitionValue for String {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Text
  }

  /// Removes one pair of quotes around the whole text, which keep its commas, brackets and `;` from being syntax. Any
  /// other quote is refused.
  fn parse(text: &str) -> Result<Self, String> {
    let text: &str = text
      .strip_prefix('"')
      .and_then(|text| text.strip_suffix('"'))
      .unwrap_or(text);

    if text.contains('"') {
      return Err(Self::from(
        "has a quote that is not one of a pair around the whole text",
      ));
    }

    if text.is_empty() {
      return Err(Self::from("is empty"));
    }

    Ok(Self::from(text))
  }
}

impl DefinitionValue for Condition {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Condition
  }

  fn parse(text: &str) -> Result<Self, String> {
    Self::parse_in(text, None)
  }

  fn parse_in(text: &str, scope: Option<ExpressionScope<'_>>) -> Result<Self, String> {
    let scope: ExpressionScope<'_> =
      scope.ok_or_else(|| String::from("is a condition, and this kind is read without the game's facts"))?;

    Self::read(text, scope).map_err(|errors| {
      errors
        .iter()
        .map(ExpressionError::to_string)
        .collect::<Vec<String>>()
        .join("; ")
    })
  }
}

impl DefinitionValue for ExpressionEntity {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Entity
  }

  fn parse(text: &str) -> Result<Self, String> {
    Self::parse_in(text, None)
  }

  fn parse_in(text: &str, scope: Option<ExpressionScope<'_>>) -> Result<Self, String> {
    let scope: ExpressionScope<'_> =
      scope.ok_or_else(|| String::from("names an entity, and this kind is read without the game's facts"))?;

    Self::read(text, scope)
  }
}
