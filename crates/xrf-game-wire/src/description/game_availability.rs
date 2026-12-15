use serde::{Deserialize, Serialize};

/// Which runs hold a console command or take a launch option, as the game declares it: every run, or development runs
/// only (`--development`). Written by its lowercase name (`release`, `development`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameAvailability {
  /// Every run holds or takes it, release included.
  Release,
  /// Only a development run holds or takes it.
  Development,
}
