use xrf_ltx::{Condlist, LtxValue};

/// Type that a schema writes by its name alone, whose value is one text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LtxSchemaScalar {
  F32,
  U8,
  U16,
  U32,
  I8,
  I16,
  I32,
  Bool,
  String,
  Vector,
  Rgb,
  Rgba,
  Section,
  Condlist,
  Any,
  Condition,
  EntityExpression,
}

impl LtxSchemaScalar {
  /// Every scalar, in the order of the guide.
  pub const ALL: [Self; 17] = [
    Self::F32,
    Self::U8,
    Self::U16,
    Self::U32,
    Self::I8,
    Self::I16,
    Self::I32,
    Self::Bool,
    Self::String,
    Self::Vector,
    Self::Rgb,
    Self::Rgba,
    Self::Section,
    Self::Condlist,
    Self::Any,
    Self::Condition,
    Self::EntityExpression,
  ];

  /// Returns the scalar that a schema writes as `name`.
  pub fn find(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|scalar| scalar.as_name() == name)
  }

  /// Returns the name a schema writes.
  pub fn as_name(self) -> &'static str {
    match self {
      Self::F32 => "f32",
      Self::U8 => "u8",
      Self::U16 => "u16",
      Self::U32 => "u32",
      Self::I8 => "i8",
      Self::I16 => "i16",
      Self::I32 => "i32",
      Self::Bool => "bool",
      Self::String => "string",
      Self::Vector => "vector",
      Self::Rgb => "rgb",
      Self::Rgba => "rgba",
      Self::Section => "section",
      Self::Condlist => "condlist",
      Self::Any => "any",
      Self::Condition => "condition",
      Self::EntityExpression => "entity_expression",
    }
  }

  /// Returns the description for a person.
  pub fn get_help(self) -> &'static str {
    match self {
      Self::F32 => "Number, with or without a fraction.",
      Self::U8 => "Whole number from 0 to 255.",
      Self::U16 => "Whole number from 0 to 65535.",
      Self::U32 => "Whole number from 0 to 4294967295.",
      Self::I8 => "Whole number from -128 to 127.",
      Self::I16 => "Whole number from -32768 to 32767.",
      Self::I32 => "Whole number from -2147483648 to 2147483647.",
      Self::Bool => "`true` or `false`.",
      Self::String => "Text that is not empty.",
      Self::Vector => "Three numbers split by commas, such as a position.",
      Self::Rgb => "Three numbers split by commas, a color.",
      Self::Rgba => "Four numbers split by commas, a color and its opacity.",
      Self::Section => "Name of a section.",
      Self::Condlist => "X-Ray condition list.",
      Self::Any => "Any value, unchecked.",
      Self::Condition => "Condition of the game, which the game alone checks.",
      Self::EntityExpression => "Text that names an entity, which the game alone checks.",
    }
  }

  /// Returns whether bounds and a unit go with the type.
  pub(crate) fn is_number(self) -> bool {
    self.is_whole() || matches!(self, Self::F32 | Self::Vector)
  }

  /// Returns whether the value is a whole number.
  pub(crate) fn is_whole(self) -> bool {
    self.get_whole_range().is_some()
  }

  /// Returns whether the value is written as several numbers, so commas split it.
  pub(crate) fn is_split(self) -> bool {
    matches!(self, Self::Vector | Self::Rgb | Self::Rgba)
  }

  /// Checks that `text` is a value of this type, as far as the text alone tells.
  ///
  /// # Errors
  ///
  /// Returns the reason it is not, phrased with the field as its subject.
  pub(crate) fn check_text(self, text: &str) -> Result<(), String> {
    if let Some((least, greatest)) = self.get_whole_range() {
      return text
        .parse::<i64>()
        .ok()
        // An unsigned number takes no sign, not even on a zero.
        .filter(|number| (least..=greatest).contains(number) && !(least == 0 && text.starts_with('-')))
        .map(drop)
        .ok_or_else(|| format!("'{text}' is no whole number from {least} to {greatest}"));
    }

    match self {
      Self::F32 => Self::check_number(text),
      Self::Vector | Self::Rgb => Self::check_numbers(text, 3, "three"),
      Self::Rgba => Self::check_numbers(text, 4, "four"),
      Self::Bool => match text {
        "true" | "false" => Ok(()),
        _ => Err(format!("'{text}' is neither 'true' nor 'false'")),
      },
      Self::String => match LtxValue::unquote_text(text)? {
        "" => Err(String::from("is empty")),
        _ => Ok(()),
      },
      Self::Section if text.is_empty() => Err(String::from("names no section")),
      Self::Condlist if text.is_empty() => Err(String::from("is empty")),
      Self::Condlist => Condlist::parse(text).map(drop).map_err(|error| error.to_string()),
      _ => Ok(()),
    }
  }

  /// Returns the least and the greatest whole number, `None` for a type that is no whole number.
  pub(crate) fn get_whole_range(self) -> Option<(i64, i64)> {
    match self {
      Self::U8 => Some((0, i64::from(u8::MAX))),
      Self::U16 => Some((0, i64::from(u16::MAX))),
      Self::U32 => Some((0, i64::from(u32::MAX))),
      Self::I8 => Some((i64::from(i8::MIN), i64::from(i8::MAX))),
      Self::I16 => Some((i64::from(i16::MIN), i64::from(i16::MAX))),
      Self::I32 => Some((i64::from(i32::MIN), i64::from(i32::MAX))),
      _ => None,
    }
  }

  fn check_number(text: &str) -> Result<(), String> {
    text
      .parse::<f32>()
      .ok()
      // Rust parses `inf` and `nan` as numbers, and a number past the type's range as infinite.
      .filter(|number| number.is_finite())
      .map(drop)
      .ok_or_else(|| format!("'{text}' is no number"))
  }

  /// Checks that `text` is `count` numbers split by commas, `count` also given as a word.
  fn check_numbers(text: &str, count: usize, word: &str) -> Result<(), String> {
    let numbers: Vec<&str> = text.split(',').map(str::trim).collect();

    numbers.iter().try_for_each(|number| Self::check_number(number))?;

    if numbers.len() == count {
      Ok(())
    } else {
      Err(format!(
        "holds {} numbers, and takes {word} split by commas",
        numbers.len()
      ))
    }
  }
}
