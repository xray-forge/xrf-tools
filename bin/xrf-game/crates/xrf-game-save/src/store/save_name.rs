use std::fmt::{self, Display, Formatter};

use xrf_error::{XrfError, XrfResult};

/// A save's name as the player gave it, kept in its header: any text of a line, which lists, loads and deletes it. Two
/// names are the same name whatever their case, so a save under a name replaces the one that has it. The file it is
/// kept in is named by a [`SaveSlot`](crate::SaveSlot) of the store's.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SaveName(String);

impl SaveName {
  /// Longest name, in characters.
  pub const MAX_CHARS: usize = 64;

  /// The name of quick-save `number`, counted from 1.
  pub fn quick(number: usize) -> Self {
    Self(format!("Quick save {number}"))
  }

  /// Validates a name as typed, trimmed of the spaces around it.
  ///
  /// # Errors
  ///
  /// When it is empty, longer than [`Self::MAX_CHARS`] or holds a control character, as a line break.
  pub fn new(name: &str) -> XrfResult<Self> {
    let name: &str = name.trim();

    if name.is_empty() {
      return Err(XrfError::invalid("A save's name is empty"));
    }

    if name.chars().count() > Self::MAX_CHARS {
      return Err(XrfError::invalid(format!(
        "Save name '{name}' is longer than {} characters",
        Self::MAX_CHARS
      )));
    }

    if name.chars().any(char::is_control) {
      return Err(XrfError::invalid(format!(
        "Save name '{}' holds a control character",
        name.escape_debug()
      )));
    }

    Ok(Self(name.to_owned()))
  }

  /// Whether `name` is this name, whatever the case of either.
  pub fn is_same(&self, name: &str) -> bool {
    self.0.to_lowercase() == name.to_lowercase()
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl Display for SaveName {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.0)
  }
}
