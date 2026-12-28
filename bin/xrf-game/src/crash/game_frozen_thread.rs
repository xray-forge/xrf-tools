use std::fmt;

use serde::{Deserialize, Serialize};

/// Thread that stood still in a freeze.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameFrozenThread {
  /// Name of the thread, as its dump shows it on macOS.
  pub name: String,
  /// System's id of the thread in the run's process, as its dump shows it on Windows.
  pub id: u32,
  /// Time it had stood still when the freeze was found.
  pub seconds: u32,
}

impl fmt::Display for GameFrozenThread {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}", self.name)?;

    if cfg!(windows) {
      write!(formatter, " (thread {})", self.id)?;
    }

    write!(formatter, " for {} s", self.seconds)
  }
}
