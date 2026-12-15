use std::collections::BTreeMap;

use crate::record::game_recorded_command::GameRecordedCommand;
use crate::record::game_recorded_digest::GameRecordedDigest;

/// One stretch of a recording: its commands and state digests by tick, in the order they were taken from the tick it
/// starts at, the session's start or the tick of the state a load put in place.
#[derive(Debug, Default)]
pub(crate) struct GameReplayPart {
  pub(crate) start: u64,
  pub(crate) commands: Vec<(u64, GameRecordedCommand)>,
  pub(crate) digests: BTreeMap<u64, GameRecordedDigest>,
}
