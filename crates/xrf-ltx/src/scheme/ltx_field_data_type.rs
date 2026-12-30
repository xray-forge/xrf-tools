use std::fmt::Display;

use crate::scheme::TupleSeparator;
use crate::syntax::{LTX_SYMBOL_ARRAY, LTX_SYMBOL_OPTIONAL};

#[derive(Clone, Debug, PartialEq)]
pub enum LtxFieldDataType {
  TypeAny,
  TypeBool,
  TypeCondlist,
  TypeConst(String),
  TypeEnum(Vec<String>),
  TypeF32,
  TypeI16,
  TypeI32,
  TypeI8,
  TypeRgb,
  TypeRgba,
  /// Name of a section of the config, or one of these words in its place.
  TypeSection(Vec<String>),
  TypeString,
  TypeTuple(Vec<Self>, Vec<String>, TupleSeparator),
  TypeU16,
  TypeU32,
  TypeU8,
  TypeVector,
}

impl LtxFieldDataType {
  /// Parses the type a scheme field declares, without its `?` and `[]`.
  ///
  /// `Err` carries the reason the declaration is invalid.
  pub fn from_field_data(data: &str) -> Result<Self, String> {
    let data: &str = data.strip_prefix(LTX_SYMBOL_OPTIONAL).unwrap_or(data);
    let data: &str = data.strip_suffix(LTX_SYMBOL_ARRAY).unwrap_or(data);

    Ok(match data {
      "bool" => Self::TypeBool,
      "condlist" => Self::TypeCondlist,
      "f32" => Self::TypeF32,
      "i16" => Self::TypeI16,
      "i32" => Self::TypeI32,
      "i8" => Self::TypeI8,
      "rgb" => Self::TypeRgb,
      "rgba" => Self::TypeRgba,
      "section" => Self::TypeSection(Vec::new()),
      "string" => Self::TypeString,
      "u16" => Self::TypeU16,
      "u32" => Self::TypeU32,
      "u8" => Self::TypeU8,
      "vector" => Self::TypeVector,
      _ => {
        let (kind, parameters): (&str, &str) = data.split_once(':').unwrap_or((data, ""));

        match kind {
          "const" => Self::parse_const(parameters)?,
          "enum" => Self::TypeEnum(Self::parse_words(kind, parameters)?),
          "section" => Self::TypeSection(Self::parse_words(kind, parameters)?),
          _ => match TupleSeparator::from_tuple_kind(kind) {
            Some(separator) => Self::parse_tuple(separator, parameters)?,
            None => return Err(format!("Unknown type '{data}'")),
          },
        }
      }
    })
  }

  /// Returns whether the declared type is an array.
  pub fn is_field_data_array(data: &str) -> bool {
    data.ends_with(LTX_SYMBOL_ARRAY)
  }

  /// Returns whether the declared type is optional, in the parentheses a tuple's type may have too.
  pub fn is_field_data_optional(data: &str) -> bool {
    data
      .trim_start_matches(|character: char| character == '(' || character.is_whitespace())
      .starts_with(LTX_SYMBOL_OPTIONAL)
  }
}

impl LtxFieldDataType {
  /// Returns the words the type `kind` lists after its colon.
  fn parse_words(kind: &str, parameters: &str) -> Result<Vec<String>, String> {
    let words: Vec<String> = parameters
      .split(',')
      .map(str::trim)
      .filter(|word| !word.is_empty())
      .map(String::from)
      .collect();

    if words.is_empty() {
      Err(format!("Expected a comma separated list of words after '{kind}:'"))
    } else {
      Ok(words)
    }
  }

  fn parse_const(parameters: &str) -> Result<Self, String> {
    let value: &str = parameters.trim();

    if value.is_empty() {
      Err(String::from("Expected a value after 'const:'"))
    } else {
      Ok(Self::TypeConst(value.into()))
    }
  }

  fn parse_tuple(separator: TupleSeparator, parameters: &str) -> Result<Self, String> {
    let mut types: Vec<Self> = Vec::new();
    let mut types_raw: Vec<String> = Vec::new();

    for entry in Self::split_tuple_entries(parameters)? {
      let entry: &str = entry.trim();

      match Self::parse_tuple_entry(entry)? {
        Self::TypeTuple(_, _, _) => return Err(String::from("A tuple cannot contain another tuple")),
        data_type => {
          types.push(data_type);
          types_raw.push(String::from(entry));
        }
      }
    }

    Ok(Self::TypeTuple(types, types_raw, separator))
  }

  fn split_tuple_entries(value: &str) -> Result<Vec<&str>, String> {
    let mut entries: Vec<&str> = Vec::new();
    let mut start: usize = 0;
    let mut depth: usize = 0;

    for (index, character) in value.char_indices() {
      match character {
        '(' => depth += 1,
        ')' => {
          if depth == 0 {
            return Err(String::from("Unexpected closing parenthesis in a tuple"));
          }

          depth -= 1;
        }
        ',' if depth == 0 => {
          entries.push(&value[start..index]);
          start = index + character.len_utf8();
        }
        _ => {}
      }
    }

    if depth != 0 {
      return Err(String::from("Expected a closing parenthesis in a tuple"));
    }

    entries.push(&value[start..]);

    Ok(entries)
  }

  /// Parses one type of a tuple; parentheses around it keep the commas of its words apart from the tuple's own.
  fn parse_tuple_entry(entry: &str) -> Result<Self, String> {
    let grouped: Option<&str> = entry.strip_prefix('(').and_then(|entry| entry.strip_suffix(')'));
    let data: &str = grouped.unwrap_or(entry).trim();

    if data.is_empty() {
      return Err(String::from("Expected a type for every value of a tuple"));
    }

    if grouped.is_none() && data.trim_start_matches(LTX_SYMBOL_OPTIONAL).starts_with("enum") {
      return Err(String::from("An enum in a tuple must be enclosed in parentheses"));
    }

    if Self::is_field_data_array(data) {
      return Err(String::from("A tuple cannot contain a list"));
    }

    Self::from_field_data(data)
  }
}

impl Display for LtxFieldDataType {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let type_string: String = match self {
      Self::TypeAny => String::from("any"),
      Self::TypeBool => String::from("bool"),
      Self::TypeCondlist => String::from("condlist"),
      Self::TypeConst(value) => format!("const:{value}"),
      Self::TypeEnum(values) => format!("enum:{}", values.join(",")),
      Self::TypeF32 => String::from("f32"),
      Self::TypeI16 => String::from("i16"),
      Self::TypeI32 => String::from("i32"),
      Self::TypeI8 => String::from("i8"),
      Self::TypeRgb => String::from("rgb"),
      Self::TypeRgba => String::from("rgba"),
      Self::TypeSection(words) if words.is_empty() => String::from("section"),
      Self::TypeSection(words) => format!("section:{}", words.join(",")),
      Self::TypeString => String::from("string"),
      Self::TypeTuple(_, raw_types, separator) => match separator {
        TupleSeparator::Comma => format!("tuple:{}", raw_types.join(",")),
        TupleSeparator::Pipe => format!("tuple@pipe:{}", raw_types.join(",")),
      },
      Self::TypeU16 => String::from("u16"),
      Self::TypeU32 => String::from("u32"),
      Self::TypeU8 => String::from("u8"),
      Self::TypeVector => String::from("vector"),
    };

    write!(formatter, "{type_string}")
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_pipe_tuple_with_grouped_enum() {
    let data_type: LtxFieldDataType = LtxFieldDataType::from_field_data("tuple@pipe:(enum:hit,miss),condlist")
      .expect("Expected pipe tuple type to parse");

    assert_eq!(
      data_type,
      LtxFieldDataType::TypeTuple(
        vec![
          LtxFieldDataType::TypeEnum(vec![String::from("hit"), String::from("miss")]),
          LtxFieldDataType::TypeCondlist,
        ],
        vec![String::from("(enum:hit,miss)"), String::from("condlist")],
        TupleSeparator::Pipe,
      )
    );
  }

  #[test]
  fn rejects_ungrouped_enum_in_tuple() {
    let error: String = LtxFieldDataType::from_field_data("tuple@pipe:enum:hit,condlist")
      .expect_err("Expected ungrouped enum tuple entry to fail");

    assert!(error.contains("must be enclosed in parentheses"), "{error}");
  }

  #[test]
  fn names_each_type_as_a_scheme_file_spells_it() {
    for spelling in [
      "bool",
      "condlist",
      "f32",
      "i16",
      "i32",
      "i8",
      "rgb",
      "rgba",
      "section",
      "section:none",
      "string",
      "u16",
      "u32",
      "u8",
      "vector",
    ] {
      assert_eq!(
        LtxFieldDataType::from_field_data(spelling).unwrap().to_string(),
        spelling
      );
    }
  }

  #[test]
  fn supports_explicit_comma_tuple_separator() {
    let data_type: LtxFieldDataType =
      LtxFieldDataType::from_field_data("tuple@comma:string,u32").expect("Expected comma tuple type to parse");

    assert_eq!(data_type.to_string(), "tuple:string,u32");
  }

  #[test]
  fn refuses_a_list_inside_a_tuple_but_not_a_list_of_tuples() {
    for declared in ["tuple@pipe:f32[],string", "tuple@pipe:string,(f32[])"] {
      assert_eq!(
        LtxFieldDataType::from_field_data(declared),
        Err(String::from("A tuple cannot contain a list"))
      );
    }

    assert!(LtxFieldDataType::from_field_data("tuple@pipe:string,f32[]").is_ok());
  }

  #[test]
  fn refuses_a_type_it_does_not_know_wherever_it_stands() {
    for (declared, unknown) in [
      ("f23", "f23"),
      ("?f23[]", "f23"),
      ("enums:a,b", "enums:a,b"),
      ("tuple:f32,f32,f23", "f23"),
      ("tuple@pipe:string,(f23)", "f23"),
      ("tuple@semicolon:f32", "tuple@semicolon:f32"),
    ] {
      assert_eq!(
        LtxFieldDataType::from_field_data(declared).expect_err(declared),
        format!("Unknown type '{unknown}'")
      );
    }
  }
}
