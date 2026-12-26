use xrf_game_loop::LoopSession;
use xrf_game_state::GameState;

use crate::session::record::game_replay_verdict::GameReplayVerdictSlot;

/// Loop session that replays and checks a recording, with the verdict set at its end.
pub(crate) struct GameReplaySession {
  pub(crate) session: LoopSession<GameState>,
  pub(crate) verdict: GameReplayVerdictSlot,
}
