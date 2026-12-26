use serde::{Deserialize, Serialize};

use crate::description::game_description_digest::GameDescriptionDigest;

/// Details a bridge needs to attach to a running game. A game started with `--listen` writes them to `attach.json` in
/// its directory.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GameAttach {
  /// Loopback port the game listens on.
  pub port: u16,
  /// Per-run token, which a connection must send first.
  pub token: String,
  /// Game process id.
  pub process: u32,
  /// Digest of the description the game answers `describe` with, as in its `ready` event.
  pub description_digest: GameDescriptionDigest,
  /// Whether this is a development run, as in the `ready` event.
  #[serde(rename = "development")]
  pub is_development: bool,
}

impl GameAttach {
  /// File name in the game directory.
  pub const FILE_NAME: &'static str = "attach.json";
}
