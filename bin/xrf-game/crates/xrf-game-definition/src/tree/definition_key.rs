use std::fmt::{self, Display, Formatter};

/// Kind and name that identify a definition, written `weapon.wpn_ak74`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DefinitionKey {
  pub kind: String,
  pub name: String,
}

impl DefinitionKey {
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
}

impl Display for DefinitionKey {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}.{}", self.kind, self.name)
  }
}
