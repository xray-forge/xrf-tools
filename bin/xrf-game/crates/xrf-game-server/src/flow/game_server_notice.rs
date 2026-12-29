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

/// Change in the server's flow, taken in order through `GameServer::take_notices`.
pub enum GameServerNotice<P: GameLoadParts> {
  /// The run's host was built, and is kept for every later game.
  Host(Arc<P::Host>),
  /// The run's host opened before any game did not open, for this reason. A start of a game tries again.
  HostFailed(String),
  /// A load began at `started`, shown and logged as `name`, with its stages reported to `progress`; a restored save
  /// reports none. It holds the game until `GameServer::release`.
  Loading {
    load: GameLoadId,
    kind: GameLoadKind,
    name: String,
    progress: Arc<GameLoadProgress>,
    started: Instant,
  },
  /// Picture shown while the load reads.
  Picture(P::Picture),
  /// A game opened and its simulation runs.
  Opened(Box<GameServerOpened<P>>),
  /// A seamless level change read its level, which the loop enters after the server's next pump. The view must be
  /// covered from now, as the next frames place the player on a level not shown yet.
  Entering,
  /// The running game entered another level through a level change or a replay.
  Entered(Box<GameServerEntered<P>>),
  /// A level was read in the background, to keep loaded beside the shown level.
  Preloaded(Box<GameServerPreloaded<P>>),
  /// A save was restored on the shown level, with the player at this heading.
  Restored(MovementHeading),
  /// A load failed with `failure` and released its hold. [`GameLoadKind`] says what state it leaves.
  Failed {
    load: GameLoadId,
    kind: GameLoadKind,
    failure: String,
  },
  /// The running or loading game stopped, and its loop joined.
  Stopped,
  /// A replay that ends the run reached its recording's end with this verdict.
  Replayed(GameReplayVerdict),
}
