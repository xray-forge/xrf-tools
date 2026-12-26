use serde::{Deserialize, Serialize};

/// Command to a level's music.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WorldMusicCommand {
  /// Returns to the game's schedule: stops a track chosen by hand and picks the next as the game would.
  Schedule,
  /// Plays a track by its entry name from the start, repeating it until the schedule is restored.
  Play { track: String },
  /// Continues the current track from `position`, in milliseconds.
  Seek { position: u64 },
}
