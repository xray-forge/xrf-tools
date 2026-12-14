use xrf_error::{XrfError, XrfResult};

use crate::reference::state_key_space::StateKeySpace;

/// The key spaces a save writes and reads references through, one per table of game data.
#[derive(Default)]
pub struct StateKeys<'a> {
  spaces: Vec<&'a dyn StateKeySpace>,
}

impl<'a> StateKeys<'a> {
  /// Adds `space`, which answers for its own name.
  pub fn with(mut self, space: &'a dyn StateKeySpace) -> Self {
    self.spaces.push(space);
    self
  }

  /// Returns the key of entry `index` in `space`.
  ///
  /// # Errors
  ///
  /// When no space has that name or its table has no such entry.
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
  /// When no space has that name or its table has no entry by that key.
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
