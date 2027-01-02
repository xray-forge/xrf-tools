use xrf_definition::DefinitionKey;
use xrf_game_expression::{Condition, ExpressionError, ExpressionObject, ExpressionScope};
use xrf_ltx::LtxValue;
use xrf_math::glam::Vec3;

use crate::schema::definition_bounds::DefinitionBounds;
use crate::schema::definition_number_type::DefinitionNumberType;
use crate::schema::definition_value_type::DefinitionValueType;

/// Type read from one text of a definition.
pub trait DefinitionValue: Sized {
  /// Whether it keeps what its text reads while the game plays, such as `event.killer`, and finds the value itself.
  const KEEPS_READS: bool = false;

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

  /// Returns a value within `bounds` to hold the place of the one that `text` reads while the game plays, or `None`
  /// for a type that takes only what is written out, or that reads values by itself.
  fn stand_in(_text: &str, _bounds: &DefinitionBounds) -> Option<Self> {
    None
  }

  /// Returns the definition this value refers to, if any.
  fn get_reference(&self) -> Option<DefinitionKey> {
    None
  }
}

impl DefinitionValue for f32 {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Number(DefinitionNumberType::F32)
  }

  fn parse(text: &str) -> Result<Self, String> {
    text
      .parse::<Self>()
      .ok()
      // Rust parses `inf` and `nan` as numbers, and a number past the type's range as infinite.
      .filter(|number: &Self| number.is_finite())
      .ok_or_else(|| format!("'{text}' is no number"))
  }

  fn stand_in(_text: &str, bounds: &DefinitionBounds) -> Option<Self> {
    Self::parse(&bounds.find_number()?.to_string()).ok()
  }
}

/// Implements [`DefinitionValue`] for unsigned whole number types.
macro_rules! impl_whole_value {
  ($($whole:ty => $number:ident),+) => {
    $(impl DefinitionValue for $whole {
      fn describe() -> DefinitionValueType {
        DefinitionValueType::Number(DefinitionNumberType::$number)
      }

      fn parse(text: &str) -> Result<Self, String> {
        text
          .parse()
          .map_err(|_| format!("'{text}' is no whole number from 0 to {}", Self::MAX))
      }

      fn stand_in(_text: &str, bounds: &DefinitionBounds) -> Option<Self> {
        Self::parse(&bounds.find_number()?.to_string()).ok()
      }
    })+
  };
}

impl_whole_value!(u8 => U8, u16 => U16, u32 => U32);

impl DefinitionValue for i32 {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Number(DefinitionNumberType::I32)
  }

  fn parse(text: &str) -> Result<Self, String> {
    text
      .parse()
      .map_err(|_| format!("'{text}' is no whole number from {} to {}", Self::MIN, Self::MAX))
  }

  fn stand_in(_text: &str, bounds: &DefinitionBounds) -> Option<Self> {
    Self::parse(&bounds.find_number()?.to_string()).ok()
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

  fn stand_in(_text: &str, _bounds: &DefinitionBounds) -> Option<Self> {
    Some(false)
  }
}

impl DefinitionValue for String {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Text
  }

  fn parse(text: &str) -> Result<Self, String> {
    match LtxValue::unquote_text(text)? {
      "" => Err(Self::from("is empty")),
      text => Ok(Self::from(text)),
    }
  }

  fn stand_in(text: &str, _bounds: &DefinitionBounds) -> Option<Self> {
    Some(Self::from(text))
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

impl DefinitionValue for ExpressionObject {
  const KEEPS_READS: bool = true;

  fn describe() -> DefinitionValueType {
    DefinitionValueType::Object
  }

  fn parse(text: &str) -> Result<Self, String> {
    Self::parse_in(text, None)
  }

  fn parse_in(text: &str, scope: Option<ExpressionScope<'_>>) -> Result<Self, String> {
    let scope: ExpressionScope<'_> =
      scope.ok_or_else(|| String::from("names an object, and this kind is read without the game's facts"))?;

    Self::read(text, scope)
  }
}
