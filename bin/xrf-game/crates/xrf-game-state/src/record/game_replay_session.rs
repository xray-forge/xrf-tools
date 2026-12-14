use xrf_game_loop::LoopSession;

use crate::record::game_replay_verdict::GameReplayVerdictSlot;
use crate::state::game_state::GameState;

/// A replay made ready for the loop: the session that replays and checks it, and the verdict its check sets at the
/// recording's end, which the main thread reads.
pub(crate) struct GameReplaySession {
  pub session: LoopSession<GameState>,
  pub verdict: GameReplayVerdictSlot,
}
