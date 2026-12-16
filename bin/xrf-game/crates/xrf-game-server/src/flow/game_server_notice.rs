use std::sync::Arc;
use std::time::Instant;

use xrf_game_state::GameReplayVerdict;

use crate::flow::game_server_entered::GameServerEntered;
use crate::flow::game_server_opened::GameServerOpened;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;

/// News of the server's flow for whoever shows the game, taken in order after each line's effects and once a frame
/// after the server's pump (`GameServer::take_notices`).
pub enum GameServerNotice<P: GameLoadParts> {
  /// The run's host was built by an opening, kept by the server for every later game.
  Host(Arc<P::Host>),
  /// A load began at `started`, a new game's or a level change's: `name` as its view and log name it, its stages
  /// reported to `progress`. It holds the game until released (`GameServer::release`).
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
  /// The running game's loop entered another level, in place of the level shown, a level change's or a replay's.
  Entered(Box<GameServerEntered<P>>),
  /// A load failed for the reason given, its hold ended: a game that did not open leaves no game, a level change that
  /// failed leaves the game on its level.
  Failed(String),
  /// The game running or loading stopped, its loop joined.
  Stopped,
  /// A replay asked to end the run at its recording's end reached it, with its verdict.
  Replayed(GameReplayVerdict),
}
