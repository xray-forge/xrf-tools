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

  /// Removes one pair of quotes around the whole text, which keep a `;` or `//` from starting a comment.
  ///
  /// Any other quote is refused: in a list it is usually half of a text split at a comma.
  fn parse(text: &str) -> Result<Self, String> {
    let text: &str = text
      .strip_prefix('"')
      .and_then(|text| text.strip_suffix('"'))
      .unwrap_or(text);

    if text.contains('"') {
      return Err(Self::from(
        "has a quote that is not one of a pair around the whole text; a text in a list holds no comma",
      ));
    }

    if text.is_empty() {
      return Err(Self::from("is empty"));
    }

    Ok(Self::from(text))
  }
}
