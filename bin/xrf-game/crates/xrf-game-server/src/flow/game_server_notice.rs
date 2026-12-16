use std::sync::Arc;
use std::time::Instant;

use xrf_game_state::GameReplayVerdict;

use crate::flow::game_server_opened::GameServerOpened;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;

/// News of the server's flow for whoever shows the game, taken in order after each line's effects and once a frame
/// after the server's pump (`GameServer::take_notices`).
pub enum GameServerNotice<P: GameLoadParts> {
  /// The run's host was built by an opening, kept by the server for every later game.
  Host(Arc<P::Host>),
  /// A load began at `started`: `name` as its view and log name it, its stages reported to `progress`. It holds the
  /// game until released (`GameServer::release`).
  Loading {
    load: GameLoadId,
    name: String,
    progress: Arc<GameLoadProgress>,
    started: Instant,
  },
  /// The picture shown while the load reads.
  Picture(P::Picture),
  /// A game opened, its simulation running.
  Opened(Box<GameServerOpened<P>>),
  /// A game did not open, for the reason given, leaving no game; its hold ended.
  Failed(String),
  /// The game running or loading stopped, its loop joined.
  Stopped,
  /// A replay asked to end the run at its recording's end reached it, with its verdict.
  Replayed(GameReplayVerdict),
}
