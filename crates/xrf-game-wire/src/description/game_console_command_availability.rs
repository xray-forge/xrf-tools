use serde::{Deserialize, Serialize};

/// Which runs hold a console command, as its declaration states it: every run, or development runs only. Written by
/// its lowercase name (`release`, `development`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameConsoleCommandAvailability {
  /// Every run holds it, release included.
  Release,
  /// Only a development run holds it.
  Development,
}
