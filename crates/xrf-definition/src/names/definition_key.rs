use std::fmt::{self, Display, Formatter};

use xrf_text::EditDistance;

/// Kind and name that identify a definition, written `weapon.wpn_ak74`. Dots in a name group definitions, as in
/// `fact.jup_b32.is_robbed`, and mean nothing else.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DefinitionKey {
  pub kind: String,
  pub name: String,
}

impl DefinitionKey {
  pub(crate) fn new(kind: &str, name: &str) -> Self {
    Self {
      kind: String::from(kind),
      name: String::from(name),
    }
  }

  /// Checks one name between dots. Only lowercase is allowed, so two names never differ by case alone.
  ///
  /// # Errors
  ///
  /// Returns the reason `name` cannot be written in a definition file.
  pub fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
      return Err(String::from("a name between dots is empty"));
    }

    if name
      .chars()
      .all(|it| it.is_ascii_lowercase() || it.is_ascii_digit() || matches!(it, '_' | '-'))
    {
      Ok(())
    } else {
      Err(format!(
        "'{name}' is no name: write lowercase letters, digits, '_' and '-'"
      ))
    }
  }

  /// Checks every name of the dotted `path`, returning the reason the first refused one cannot be written.
  pub(crate) fn check_path(path: &str) -> Result<(), String> {
    path.split('.').try_for_each(Self::check_name)
  }

  /// Returns the reason nothing is found by the key, with the closest of `names`, those of its kind, when one is close.
  pub(crate) fn describe_missing<'a>(&self, declarer: &str, names: impl IntoIterator<Item = &'a str>) -> String {
    match EditDistance::find_closest(&self.name, names) {
      Some(name) => format!("{declarer} declares [{self}]; did you mean '{name}'?"),
      None => format!("{declarer} declares [{self}]"),
    }
  }
}

impl Display for DefinitionKey {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}.{}", self.kind, self.name)
  }
}
