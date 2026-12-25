use crate::schema::definition_value_type::DefinitionValueType;
use crate::tree::definition_key::DefinitionKey;

/// A type one text of a definition reads into. A text reads in one way alone: a file has no second spelling of a value.
pub trait DefinitionValue: Sized {
  fn describe() -> DefinitionValueType;

  /// Reads `text`, trimmed.
  ///
  /// # Errors
  ///
  /// Returns why the text is no such value, said of the field.
  fn parse(text: &str) -> Result<Self, String>;

  /// Returns the definition this value refers to, for one that does.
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
      .parse()
      .ok()
      // Rust reads `inf` and `nan` as numbers, and a number past the type's range as infinite.
      .filter(|number: &Self| number.is_finite())
      .ok_or_else(|| format!("'{text}' is no number"))
  }
}

/// Reads each of these types from a whole number it holds.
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

  /// Takes one pair of quotes around the whole text off, which keep a `;` or `//` from starting a comment. Any other
  /// quote is refused: in a list, it is most often half of a text a comma split.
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
