use serde::{Deserialize, Serialize};

use crate::session::record::game_recorded_level::GameRecordedCommand;
use crate::session::record::game_recording_header::GameRecordingHeader;

/// JSON line of a recording. The header comes first, then commands and a state digest every
/// [`xrf_game_state::GameStateDigest::INTERVAL`] ticks in tick order, then the end tick.
///
/// After a load the ticks continue from the tick of its save. A recording cut short by a crash has no end line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum GameRecordingLine {
  Header(GameRecordingHeader),
  Command {
    tick: u64,
    command: GameRecordedCommand,
  },
  /// State digest at `tick`, as sixteen hexadecimal digits, with the values of the header's fields as
  /// [`GameRecordedDigest`](crate::session::record::game_recorded_digest::GameRecordedDigest) writes them.
  Digest {
    tick: u64,
    digest: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    fields: String,
  },
  /// Load at `tick` of a state saved at tick `to`, with its whole save file as URL-safe Base64.
  Load {
    tick: u64,
    to: u64,
    save: String,
  },
  End {
    tick: u64,
  },
}
