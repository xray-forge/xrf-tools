use std::fmt::{self, Display, Formatter};

use xrf_game_serialization::StateSerialize;

/// Level of a save: its name and a fingerprint of its files, which tells a rebuilt level apart.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct SaveLevel {
  pub name: String,
  /// Hash of the level's files as the game read them; 0 when it was not computed.
  pub identity: u64,
}

impl Display for SaveLevel {
  /// Writes the name and the identity: `zaton (1f2e3d4c5b6a7980)`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{} ({:016x})", self.name, self.identity)
  }
}
