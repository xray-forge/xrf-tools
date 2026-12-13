use std::fmt::{self, Display, Formatter};

use xrf_game_objects::Archived;

/// The level a save stood on: its name and a fingerprint of the files it was built from, so a load tells a rebuilt
/// level from the same one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct SaveLevel {
  pub name: String,
  /// A hash of the level's files as the game read them; 0 where it was not taken.
  pub identity: u64,
}

impl Display for SaveLevel {
  /// Formats the name and the identity, as `zaton (1f2e3d4c5b6a7980)`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{} ({:016x})", self.name, self.identity)
  }
}
