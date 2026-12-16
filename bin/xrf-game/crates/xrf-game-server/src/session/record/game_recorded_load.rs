use crate::session::record::game_replay_part::GameReplayPart;

/// A load a recording kept: between ticks at `tick` it put in place the state whose whole save file `save` holds, and
/// the session stepped on as `after` records, from the tick that state was saved at.
#[derive(Debug)]
pub(crate) struct GameRecordedLoad {
  pub(crate) tick: u64,
  pub(crate) save: Vec<u8>,
  pub(crate) after: GameReplayPart,
}
