use serde::{Deserialize, Serialize};

use crate::description::game_description_digest::GameDescriptionDigest;

/// Attach details a `--listen` game writes to `attach.json` in its directory while running: loopback port, the token a
/// connection must send first, the game process, the digest of its description and the run's level.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GameAttach {
  /// Loopback port the game listens on.
  pub port: u16,
  /// Per-run token.
  pub token: String,
  /// Game process id.
  pub process: u32,
  /// The digest of the description the game answers `describe` with, as its `ready` event carries it.
  pub description_digest: GameDescriptionDigest,
  /// Whether the run is a development one, as its `ready` event says.
  #[serde(rename = "development")]
  pub is_development: bool,
}

impl GameAttach {
  /// File name in the game directory.
  pub const FILE_NAME: &'static str = "attach.json";
}
