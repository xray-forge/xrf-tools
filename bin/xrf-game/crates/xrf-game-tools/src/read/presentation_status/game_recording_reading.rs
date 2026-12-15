use std::path::Path;

use serde::Serialize;

use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;

/// Session recording as agents read it: the record or replay file as given to the game, null when none.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameRecordingReading {
  /// File the session records to; null when none.
  pub(crate) record_path: Option<String>,
  /// File the session replays; null when none. The status `isReplaying` tells whether it still plays.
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

  /// Returns `path` as text, as the game was given it.
  fn describe_path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
  }
}
