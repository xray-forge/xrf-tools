use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};
use xrf_text::XrayEncoding;

/// Compares two `level.ltx` by the fields the game reads of them, whatever their layout: the SDK's versions lay the
/// file out otherwise, and write a number to more digits than it keeps.
pub(super) struct LevelMapComparer;

impl LevelMapComparer {
  pub(super) const FILE_NAME: &'static str = "level.ltx";

  /// How the file `map` differs from `reference`, in words; none where the game takes one for the other.
  ///
  /// # Errors
  ///
  /// Returns an error when either does not read.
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

  /// Reads a file whose build options may end in a zero byte, with the next section after it on one line.
  fn read(bytes: &[u8]) -> XrfResult<Ltx> {
    Ltx::read_from_str(&XrayEncoding::WINDOWS_1251.decode(bytes)?.replace('\0', "\n"))
  }

  /// Whether two values are one, as text or as lists of the numbers the game reads them as.
  fn is_one(value: &str, other: &str) -> bool {
    let numbers = |value: &str| -> Option<Vec<f32>> { value.split(',').map(|it| it.trim().parse().ok()).collect() };

    value == other || numbers(value).is_some_and(|value| Some(value) == numbers(other))
  }
}
