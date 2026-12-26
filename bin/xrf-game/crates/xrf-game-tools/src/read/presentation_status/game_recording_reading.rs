use std::path::Path;

use serde::Serialize;

use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;

/// Session recording as agents read it, with paths as given to the game.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameRecordingReading {
  /// File the session records to; null when not recording.
  pub(crate) record_path: Option<String>,
  /// File the session replays; null when not replaying. The status field `isReplaying` says whether it still plays.
  pub(crate) replay_path: Option<String>,
}

impl GameRecordingReading {
  /// Creates the recording reading of `game`.
  pub(crate) fn of(game: &GamePresentationStatusGame) -> Self {
    Self {
      record_path: game.record_path.as_deref().map(Self::describe_path),
      replay_path: game.replay_path.as_deref().map(Self::describe_path),
    }
  }

  /// Formats `path` as the game was given it.
  fn describe_path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
  }
}
