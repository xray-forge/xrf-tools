use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};
use xrf_text::XrayEncoding;

/// Compares two `level.ltx` files by the fields the game reads, whatever their layout. SDK versions lay the file out
/// differently, and write a number with more digits than it keeps.
pub(super) struct LevelMapComparer;

impl LevelMapComparer {
  pub(super) const FILE_NAME: &'static str = "level.ltx";

  /// Lists the differences between `map` and `reference`; empty when the game reads both the same.
  ///
  /// # Errors
  ///
  /// Returns an error when either file does not read.
  pub(super) fn list_differences(map: &[u8], reference: &[u8]) -> XrfResult<Vec<String>> {
    let (map, reference) = (Self::read(map)?, Self::read(reference)?);
    let mut differences: Vec<String> = Vec::new();

    for (name, section) in &map {
      for (field, value) in section {
        let other: Option<&str> = reference.section(name).and_then(|other| other.get(field));

        if !other.is_some_and(|other| Self::is_one(value, other)) {
          differences.push(match other {
            Some(other) => format!("[{name}] {field} is {value}, the reference's {other}"),
            None => format!("the reference has no [{name}] {field}"),
          });
        }
      }
    }

    for (name, section) in &reference {
      let ours: Option<&Section> = map.section(name);

      for (field, _) in section {
        if ours.and_then(|ours| ours.get(field)).is_none() {
          differences.push(format!("it has no [{name}] {field}"));
        }
      }
    }

    Ok(differences)
  }

  /// Reads a file whose build options may end in a zero byte, followed by the next section on the same line.
  fn read(bytes: &[u8]) -> XrfResult<Ltx> {
    Ltx::read_from_str(&XrayEncoding::WINDOWS_1251.decode(bytes)?.replace('\0', "\n"))
  }

  /// Returns whether two values are equal, as text or as the lists of numbers the game reads.
  fn is_one(value: &str, other: &str) -> bool {
    let numbers = |value: &str| -> Option<Vec<f32>> { value.split(',').map(|it| it.trim().parse().ok()).collect() };

    value == other || numbers(value).is_some_and(|value| Some(value) == numbers(other))
  }
}
