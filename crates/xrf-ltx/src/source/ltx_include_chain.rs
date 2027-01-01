use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

/// Configs open at one point of a read, each including the next, so a loop of `#include` statements is refused.
#[derive(Debug, Default)]
pub struct LtxIncludeChain {
  open: Vec<String>,
  /// Times each config was opened over the whole read.
  opened: HashMap<String, usize>,
}

impl LtxIncludeChain {
  /// Greatest number of configs open at once, which also ends a loop that spells its paths anew on each turn.
  pub const MAX_DEPTH: usize = 64;

  /// Greatest number of times one config is opened. A config is read again for each path of includes that reaches it,
  /// and those double with every level at which two configs include the same ones.
  pub const MAX_REPEATS: usize = 1000;

  /// Opens a config, until [`Self::leave`] closes it.
  ///
  /// # Errors
  ///
  /// Returns an error naming the loop when the config is open already, or one naming the config when too many are open
  /// or it was opened too many times.
  pub fn enter(&mut self, logical_path: &str) -> XrfResult {
    if let Some(start) = self.open.iter().position(|it| it == logical_path) {
      return Err(XrfError::invalid(format!(
        "Include cycle: {} -> {logical_path}; the engine never finishes loading it",
        self.open[start..].join(" -> ")
      )));
    }

    if self.open.len() == Self::MAX_DEPTH {
      return Err(XrfError::invalid(format!(
        "Failed to include ltx file '{logical_path}', more than {} configs include one another",
        Self::MAX_DEPTH
      )));
    }

    let opened: &mut usize = self.opened.entry(String::from(logical_path)).or_default();

    if *opened == Self::MAX_REPEATS {
      return Err(XrfError::invalid(format!(
        "Failed to include ltx file '{logical_path}', it is included more than {} times",
        Self::MAX_REPEATS
      )));
    }

    *opened += 1;
    self.open.push(String::from(logical_path));

    Ok(())
  }

  /// Closes the config opened last.
  pub fn leave(&mut self) {
    self.open.pop();
  }
}
