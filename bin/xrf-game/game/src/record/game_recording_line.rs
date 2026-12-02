use serde::{Deserialize, Serialize};

use crate::record::game_recorded_command::GameRecordedCommand;
use crate::record::game_recording_header::GameRecordingHeader;

/// One JSON line of a recording, like the control endpoint protocol: the header, then commands with their ticks and a
/// state digest every [`crate::GameStateDigest::INTERVAL`] ticks in tick order, then the end tick. A recording cut
/// short by a crash has no end line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GameRecordingLine {
  Header(GameRecordingHeader),
  Command {
    tick: u64,
    command: GameRecordedCommand,
  },
  /// State digest at `tick`, as sixteen hexadecimal digits.
  Digest {
    tick: u64,
    digest: String,
  },
  End {
    tick: u64,
  },
}
