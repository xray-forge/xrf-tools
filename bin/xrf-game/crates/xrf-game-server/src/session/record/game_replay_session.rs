use xrf_game_loop::LoopSession;
use xrf_game_state::GameState;

use crate::session::record::game_replay_verdict::GameReplayVerdictSlot;

/// A replay made ready for the loop: the session that replays and checks it, and the verdict its check sets at the
/// recording's end, which the main thread reads.
pub(crate) struct GameReplaySession {
  pub(crate) session: LoopSession<GameState>,
  pub(crate) verdict: GameReplayVerdictSlot,
}
