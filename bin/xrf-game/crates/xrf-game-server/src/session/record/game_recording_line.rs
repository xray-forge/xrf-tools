use serde::{Deserialize, Serialize};

use crate::session::record::game_recorded_level::GameRecordedCommand;
use crate::session::record::game_recording_header::GameRecordingHeader;

/// One JSON line of a recording, like the control endpoint protocol: the header, then commands with their ticks and a
/// state digest every [`xrf_game_state::GameStateDigest::INTERVAL`] ticks in tick order, then the end tick. A load
/// breaks the order: the ticks after it run on from the tick it was saved at. A recording cut short by a crash has no
/// end line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum GameRecordingLine {
  Header(GameRecordingHeader),
  Command {
    tick: u64,
    command: GameRecordedCommand,
  },
  /// State digest at `tick`, as sixteen hexadecimal digits, and the values of the fields the header names in its
  /// order, as [`GameRecordedDigest`](crate::session::record::game_recorded_digest::GameRecordedDigest) writes them:
  /// none in a recording that names no fields.
  Digest {
    tick: u64,
    digest: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    fields: String,
  },
  /// A save loaded between ticks at `tick`, putting in place the state saved at tick `to`: its whole save file, URL-safe
  /// Base64, which a replay loads at the same point.
  Load {
    tick: u64,
    to: u64,
    save: String,
  },
  End {
    tick: u64,
  },
}
