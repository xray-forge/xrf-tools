use xrf_collections::BTreeMap;

use crate::session::record::game_recorded_digest::GameRecordedDigest;
use crate::session::record::game_recorded_level::GameRecordedCommand;

/// Part of a recording between loads: its commands and state digests by tick, in order.
#[derive(Debug, Default)]
pub(crate) struct GameReplayPart {
  pub(crate) start: u64,
  pub(crate) commands: Vec<(u64, GameRecordedCommand)>,
  pub(crate) digests: BTreeMap<u64, GameRecordedDigest>,
}
