use xrf_error::{XrfError, XrfResult};

/// Configs open at one point of a read, each including the next, so a loop of `#include` statements is refused.
#[derive(Debug, Default)]
pub struct LtxIncludeChain {
  open: Vec<String>,
}

impl LtxIncludeChain {
  /// Greatest number of configs open at once, which also ends a loop that spells its paths anew on each turn.
  pub const MAX_DEPTH: usize = 64;

  /// Opens a config, until [`Self::leave`] closes it.
  ///
  /// # Errors
  ///
  /// Returns an error naming the loop when the config is open already, or when too many are open.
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

    self.open.push(String::from(logical_path));

    Ok(())
  }

  /// Closes the config opened last.
  pub fn leave(&mut self) {
    self.open.pop();
  }
}
