use xrf_error::{XrfError, XrfResult};

use crate::reference::state_key_space::StateKeySpace;

/// Key spaces that a save's references go through, one for each table of game data.
#[derive(Default)]
pub struct StateKeys<'a> {
  spaces: Vec<&'a dyn StateKeySpace>,
}

impl<'a> StateKeys<'a> {
  /// Adds `space` under its own name.
  pub fn with(mut self, space: &'a dyn StateKeySpace) -> Self {
    self.spaces.push(space);
    self
  }

  /// Returns every key space, in the order added.
  pub fn iter(&self) -> impl Iterator<Item = &'a dyn StateKeySpace> {
    self.spaces.iter().copied()
  }

  /// Returns the key of entry `index` in `space`.
  ///
  /// # Errors
  ///
  /// Returns an error when no space has that name or its table has no such entry.
  pub fn find_key(&self, space: &str, index: u32) -> XrfResult<&'a str> {
    self
      .find_space(space)?
      .find_key(index)
      .ok_or_else(|| XrfError::not_found(format!("No entry {index} in key space '{space}' to name in a save")))
  }

  /// Returns the index of entry `key` in `space`.
  ///
  /// # Errors
  ///
  /// Returns an error when no space has that name or its table has no such key.
  pub fn find_index(&self, space: &str, key: &str) -> XrfResult<u32> {
    self.find_space(space)?.find_index(key).ok_or_else(|| {
      XrfError::not_found(format!(
        "No entry '{key}' in key space '{space}' for a save's reference"
      ))
    })
  }

  fn find_space(&self, space: &str) -> XrfResult<&'a dyn StateKeySpace> {
    self
      .spaces
      .iter()
      .copied()
      .find(|known| known.get_space() == space)
      .ok_or_else(|| XrfError::not_found(format!("No key space '{space}' is given to the save")))
  }
}
