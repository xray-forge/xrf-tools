use serde::{Deserialize, Serialize};

/// Runs that hold a console command or take a launch option: every run, or development runs only (`--development`). It
/// is written by its lowercase name (`release`, `development`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameAvailability {
  /// Every run, release ones included.
  Release,
  /// Development runs only.
  Development,
}
