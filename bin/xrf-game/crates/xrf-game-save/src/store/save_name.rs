use std::fmt::{self, Display, Formatter};

use xrf_error::{XrfError, XrfResult};

/// Name the player gave a save, one line of any text, kept in the save's header.
///
/// Names are compared without case, so a save replaces the one with the same name. The file is named by a
/// [`SaveSlot`](crate::SaveSlot) instead.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SaveName(String);

impl SaveName {
  /// Longest name, in characters.
  pub const MAX_CHARS: usize = 64;

  /// Creates the name of quick-save `number`, counted from 1.
  pub fn quick(number: usize) -> Self {
    Self(format!("Quick save {number}"))
  }

  /// Creates a name from typed text, without the spaces around it.
  ///
  /// # Errors
  ///
  /// Returns an error when the name is empty, longer than [`Self::MAX_CHARS`] or has a control character such as a line
  /// break.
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

  /// Returns whether `name` is this name, ignoring case.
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
