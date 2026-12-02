use serde::{Deserialize, Serialize};

/// Attach details a `--listen` game writes to `attach.json` in its folder while running: loopback port, the token a
/// connection must send first, and game identity.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GameAttach {
  /// Loopback port the game listens on.
  pub port: u16,
  /// Per-run token.
  pub token: String,
  /// Game process id.
  pub process: u32,
  /// Level shown.
  pub level: String,
}

impl GameAttach {
  /// File name in the game folder.
  pub const FILE_NAME: &'static str = "attach.json";
}
