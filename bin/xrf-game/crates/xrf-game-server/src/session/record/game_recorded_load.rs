use crate::session::record::game_replay_part::GameReplayPart;

/// Recorded load: at `tick` the state of the save file `save` replaced the session's, and `after` holds what followed,
/// from the tick of that save.
#[derive(Debug)]
pub(crate) struct GameRecordedLoad {
  pub(crate) tick: u64,
  pub(crate) save: Vec<u8>,
  pub(crate) after: GameReplayPart,
}
