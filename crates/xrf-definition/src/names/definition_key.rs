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
  /// Greatest number of names in one dotted path, so a hostile file cannot exhaust the stack.
  pub(crate) const MAX_NAMES: usize = 32;

  /// Creates the key of the definition `name` of `kind`.
  pub fn new(kind: &str, name: &str) -> Self {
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

    if name.chars().all(Self::is_name_character) {
      Ok(())
    } else {
      Err(format!(
        "'{name}' is no name: write lowercase letters, digits, '_' and '-'"
      ))
    }
  }

  /// Returns `name` in lower case, with `_` for each character that [`Self::check_name`] refuses.
  pub fn clean_name(name: &str) -> String {
    name.chars().map(Self::clean_character).collect()
  }

  /// Returns the dotted `path` with each name in it as [`Self::clean_name`] returns it.
  pub fn clean_path(path: &str) -> String {
    path
      .chars()
      .map(|it| if it == '.' { it } else { Self::clean_character(it) })
      .collect()
  }

  fn clean_character(character: char) -> char {
    let character: char = character.to_ascii_lowercase();

    if Self::is_name_character(character) {
      character
    } else {
      '_'
    }
  }

  fn is_name_character(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit() || matches!(character, '_' | '-')
  }

  /// Checks the dotted `path` and every name in it, returning the reason it cannot be written.
  pub(crate) fn check_path(path: &str) -> Result<(), String> {
    Self::check_depth(Self::count_names(path))?;

    path.split('.').try_for_each(Self::check_name)
  }

  /// Returns the number of names between the dots of `path`.
  pub(crate) fn count_names(path: &str) -> usize {
    path.split('.').count()
  }

  /// Checks that a path may have that many `names`, returning the reason it cannot be written.
  pub(crate) fn check_depth(names: usize) -> Result<(), String> {
    if names > Self::MAX_NAMES {
      Err(format!("has more than {} names between dots", Self::MAX_NAMES))
    } else {
      Ok(())
    }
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
