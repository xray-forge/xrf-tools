use std::path::Path;

use serde::Serialize;

use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;

/// The session's recording as an agent reads it: the file it is recorded to or the file it replays, each as it was
/// given to the game, null unless one was.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameRecordingReading {
  /// The file the session is recorded to, null unless one is.
  pub record_path: Option<String>,
  /// The file the session replays, null unless one is; whether its replay still plays is the status's `isReplaying`.
  pub replay_path: Option<String>,
}

impl GameRecordingReading {
  /// The reading of `game`'s recording.
  pub(crate) fn of(game: &GamePresentationStatusGame) -> Self {
    Self {
      record_path: game.record_path.as_deref().map(Self::describe_path),
      replay_path: game.replay_path.as_deref().map(Self::describe_path),
    }
  }

  /// `path` as text, as the game was given it.
  fn describe_path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
  }
}
