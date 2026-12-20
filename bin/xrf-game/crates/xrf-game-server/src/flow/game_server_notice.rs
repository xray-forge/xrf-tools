use std::sync::Arc;
use std::time::Instant;

use xrf_game_contract::MovementHeading;

use crate::flow::game_server_entered::GameServerEntered;
use crate::flow::game_server_opened::GameServerOpened;
use crate::flow::game_server_preloaded::GameServerPreloaded;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::session::record::game_replay_verdict::GameReplayVerdict;

/// News of the server's flow for whoever shows the game, taken in order after each line's effects and once a frame
/// after the server's pump (`GameServer::take_notices`).
pub enum GameServerNotice<P: GameLoadParts> {
  /// The run's host was built by an opening, kept by the server for every later game.
  Host(Arc<P::Host>),
  /// A load began at `started`: `name` as its view and log name it, its stages reported to `progress`, none for a save
  /// put in place. It holds the game until released (`GameServer::release`).
  Loading {
    load: GameLoadId,
    kind: GameLoadKind,
    name: String,
    progress: Arc<GameLoadProgress>,
    started: Instant,
  },
  /// The picture shown while the load reads.
  Picture(P::Picture),
  /// A game opened, its simulation running.
  Opened(Box<GameServerOpened<P>>),
  /// A seamless level change read its level, which the loop takes after the server's next pump: whoever shows the game
  /// covers its view from now, as the loop's next frames stand the player on a level not shown yet.
  Entering,
  /// The running game's loop entered another level, in place of the level shown, a level change's or a replay's.
  Entered(Box<GameServerEntered<P>>),
  /// A level read while the running game plays on, to keep loaded beside the level shown.
  Preloaded(Box<GameServerPreloaded<P>>),
  /// The running game's loop put a save in place of its state, on the level shown, the player facing as told.
  Restored(MovementHeading),
  /// A load failed for `failure`, its hold ended, leaving what its kind says.
  Failed {
    load: GameLoadId,
    kind: GameLoadKind,
    failure: String,
  },
  /// The game running or loading stopped, its loop joined.
  Stopped,
  /// A replay asked to end the run at its recording's end reached it, with its verdict.
  Replayed(GameReplayVerdict),
}
