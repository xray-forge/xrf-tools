use std::str::FromStr;

use xrf_error::{XrfError, XrfResult};

/// Stringify provided vector as comma-separated values.
#[inline]
pub fn vector_to_string<T: ToString>(slice: &[T]) -> String {
  vector_to_string_sep(slice, ",")
}

/// Stringify provided vector as pattern-separated values.
#[inline]
fn vector_to_string_sep<T: ToString>(slice: &[T], sep: &str) -> String {
  slice.iter().map(T::to_string).collect::<Vec<_>>().join(sep)
}

/// Parse vector of values from string.
#[inline]
pub fn vector_from_string<T: FromStr>(string: &str) -> XrfResult<Vec<T>> {
  vector_from_string_sep(string, ",")
}

/// Parse vector of values from string with separator.
#[inline]
fn vector_from_string_sep<T: FromStr>(string: &str, sep: &str) -> XrfResult<Vec<T>> {
  let source: &str = string.trim();

  if source.is_empty() {
    return Ok(vec![]);
  }

  let mut vector: Vec<T> = Vec::new();

  for it in source.split(sep) {
    vector.push(match T::from_str(it.trim()) {
      Ok(value) => value,
      _ => {
        return Err(XrfError::new_invalid_error(format!(
          "Failed to parse vector from string value \"{it}\""
        )));
      }
    });
  }

  Ok(vector)
}

/// Read vector of values from serialized by comma string.
#[inline]
pub fn vector_from_string_sized<T: FromStr>(string: &str, size: usize) -> XrfResult<Vec<T>> {
  vector_from_string_sep_sized(string, ",", size)
}

/// Read vector of values from serialized by separator string.
#[inline]
fn vector_from_string_sep_sized<T: FromStr>(string: &str, sep: &str, size: usize) -> XrfResult<Vec<T>> {
  let vector: Vec<T> = vector_from_string_sep(string, sep)?;

  if vector.len() == size {
    Ok(vector)
  } else {
    Err(XrfError::new_invalid_error(format!(
      "Failed to parse sized vector from string, not matching size ({} instead of {})",
      vector.len(),
      size
    )))
  }
}

/// Convert a snake or kebab case identifier to camel case.
///
/// Separators are dropped and the character after each is upper cased; nothing else is touched, so an already camel
/// case string survives unchanged. Used where a wire name has to become a JavaScript identifier.
pub fn format_camel_case(value: &str) -> String {
  let mut camel: String = String::with_capacity(value.len());
  let mut capitalize_next: bool = false;

  for character in value.chars() {
    match character {
      '_' | '-' => capitalize_next = true,
      _ if capitalize_next => {
        camel.extend(character.to_uppercase());
        capitalize_next = false;
      }
      _ => camel.push(character),
    }
  }

  camel
}

/// `atoi`, as the engine's LTX and XML readers read integers: the longest leading integer, sign included, or zero.
///
/// Leading whitespace is what C's `isspace` skips, never a code page's no-break space. Past the `i32` range the value
/// saturates, as MSVC's `atoi` documents, however many digits follow.
pub fn read_engine_integer(value: &str) -> i32 {
  let bytes: &[u8] = value.as_bytes();
  let start: usize = bytes
    .iter()
    .take_while(|byte| matches!(byte, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r'))
    .count();
  let is_negative: bool = bytes.get(start) == Some(&b'-');
  let sign: usize = usize::from(matches!(bytes.get(start), Some(b'+' | b'-')));
  // Accumulated toward the sign, so `i32::MIN`, which has no positive counterpart, is reached exactly.
  let mut number: i32 = 0;

  for byte in bytes[start + sign..].iter().take_while(|byte| byte.is_ascii_digit()) {
    let digit: i32 = i32::from(byte - b'0');

    number = if is_negative {
      number.saturating_mul(10).saturating_sub(digit)
    } else {
      number.saturating_mul(10).saturating_add(digit)
    };
  }

  number
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  #[test]
  fn reads_an_integer_as_atoi_does() {
    assert_eq!(read_engine_integer(" 25000"), 25000);
    assert_eq!(read_engine_integer("-3.7"), -3);
    assert_eq!(read_engine_integer("x1"), 0);
    assert_eq!(read_engine_integer("+7"), 7);
    assert_eq!(read_engine_integer("- 7"), 0);
  }

  /// MSVC's `atoi` returns `INT_MAX` or `INT_MIN` past the range, however many digits follow.
  #[test]
  fn saturates_a_number_past_the_range_however_long() {
    assert_eq!(read_engine_integer("2147483648"), i32::MAX);
    assert_eq!(read_engine_integer("-2147483649"), i32::MIN);
    assert_eq!(read_engine_integer("99999999999999999999"), i32::MAX);
    assert_eq!(read_engine_integer("-123456789012345678901234567890"), i32::MIN);
    assert_eq!(read_engine_integer("00000000000000000000000000042"), 42);
  }

  /// `atoi` skips what C's `isspace` names, and nothing a code page adds, such as Windows-1251's no-break space.
  #[test]
  fn skips_only_the_whitespace_c_skips() {
    assert_eq!(read_engine_integer("\t\n\u{b}\u{c}\r 5"), 5);
    assert_eq!(read_engine_integer("\u{a0}5"), 0);
    assert_eq!(read_engine_integer("\u{3000}5"), 0);
  }

  use super::{
    format_camel_case, read_engine_integer, vector_from_string, vector_from_string_sep, vector_from_string_sep_sized,
    vector_from_string_sized, vector_to_string, vector_to_string_sep,
  };

  #[test]
  fn test_to_camel_case() {
    assert_eq!(format_camel_case("read_geometry"), "readGeometry");
    assert_eq!(format_camel_case("equipment-icons"), "equipmentIcons");
    assert_eq!(format_camel_case("open"), "open");
    assert_eq!(format_camel_case("alreadyCamel"), "alreadyCamel");
    assert_eq!(format_camel_case("read_ogf_file"), "readOgfFile");
    assert_eq!(format_camel_case(""), "");
    // A trailing separator has nothing to raise, and must not panic or leave the separator behind.
    assert_eq!(format_camel_case("trailing_"), "trailing");
    assert_eq!(format_camel_case("__leading"), "Leading");
  }

  #[test]
  fn test_vector_to_string() -> XrfResult {
    assert_eq!(vector_to_string(&[1, 2, 3, 4]), "1,2,3,4");
    assert_eq!(vector_to_string(&["ab", "cd", "ef", "gh"]), "ab,cd,ef,gh");

    Ok(())
  }

  #[test]
  fn test_vector_to_string_sep() -> XrfResult {
    assert_eq!(vector_to_string_sep(&[1, 2, 3, 4], "#"), "1#2#3#4");
    assert_eq!(vector_to_string_sep(&["ab", "cd", "ef", "gh"], "$"), "ab$cd$ef$gh");

    Ok(())
  }

  #[test]
  fn test_vector_from_string() -> XrfResult {
    assert_eq!(vector_from_string::<i32>("1,2,3,4")?, [1, 2, 3, 4]);
    assert_eq!(
      vector_from_string::<f32>("1,2.5,-33,4.0")?,
      [1f32, 2.5f32, -33f32, 4f32]
    );
    assert_eq!(vector_from_string::<String>("a,b,c")?, ["a", "b", "c",]);

    Ok(())
  }

  #[test]
  fn test_vector_from_string_sep() -> XrfResult {
    assert_eq!(vector_from_string_sep::<i32>("1#2#3#4", "#")?, [1, 2, 3, 4]);
    assert_eq!(
      vector_from_string_sep::<f32>("1$2.5$-33$4.0", "$")?,
      [1f32, 2.5f32, -33f32, 4f32]
    );
    assert_eq!(vector_from_string_sep::<String>("a#$b#$c", "#$")?, ["a", "b", "c",]);

    Ok(())
  }

  #[test]
  fn test_vector_from_string_sized() -> XrfResult {
    assert_eq!(vector_from_string_sized::<i32>("1,2,3,4", 4)?, [1, 2, 3, 4]);
    assert_eq!(
      vector_from_string_sized::<f32>("1,2.5,-33,4.0,76", 5)?,
      [1f32, 2.5f32, -33f32, 4f32, 76f32]
    );
    assert_eq!(vector_from_string_sized::<String>("a,b,c", 3)?, ["a", "b", "c",]);
    assert_eq!(vector_from_string_sized::<String>("", 0)?, Vec::<String>::new());

    assert_eq!(
      vector_from_string_sized::<String>("", 3).unwrap_err().to_string(),
      "Invalid error: Failed to parse sized vector from string, not matching size (0 instead of 3)"
    );
    assert_eq!(
      vector_from_string_sized::<String>("a,b", 3).unwrap_err().to_string(),
      "Invalid error: Failed to parse sized vector from string, not matching size (2 instead of 3)"
    );

    Ok(())
  }

  #[test]
  fn test_vector_from_string_sep_sized() -> XrfResult {
    assert_eq!(vector_from_string_sep_sized::<i32>("1#2#3#4", "#", 4)?, [1, 2, 3, 4]);
    assert_eq!(
      vector_from_string_sep_sized::<f32>("1$2.5$-33$4.0$45", "$", 5)?,
      [1f32, 2.5f32, -33f32, 4f32, 45f32]
    );
    assert_eq!(
      vector_from_string_sep_sized::<String>("a#$b#$c", "#$", 3)?,
      ["a", "b", "c",]
    );
    assert_eq!(
      vector_from_string_sep_sized::<String>("", "#$", 0)?,
      Vec::<String>::new()
    );

    assert_eq!(
      vector_from_string_sep_sized::<String>("", "#", 3)
        .unwrap_err()
        .to_string(),
      "Invalid error: Failed to parse sized vector from string, not matching size (0 instead of 3)"
    );
    assert_eq!(
      vector_from_string_sep_sized::<String>("a#$b", "#$", 3)
        .unwrap_err()
        .to_string(),
      "Invalid error: Failed to parse sized vector from string, not matching size (2 instead of 3)"
    );

    Ok(())
  }
}
