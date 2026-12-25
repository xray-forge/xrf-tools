use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_presentation::GameRunEnd;
use xrf_game_server::{GameLoadRequest, GameServer, GameServerNotice};

use crate::directories::game_directories::GameDirectories;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::launch::game_tree_options::GameTreeOptions;
use crate::run::game_exit::GameExit;
use crate::run::headless::game_headless_server::GameHeadlessServer;

/// A recording replayed to its end with nothing presenting it (`verify`).
pub(crate) struct GameRunVerify;

impl GameRunVerify {
  /// Longest wait for the server's news before a replay's run looks again: the loop wakes its reader after publishing
  /// a frame, before its observer sets the verdict, so the wake of a recording's last tick can come before it.
  const VERDICT_WAIT: Duration = Duration::from_millis(50);

  /// Replays `replay` to its end on `tree`: its game opened and run by the server every run plays on, until the
  /// replay's verdict, however long the recording is.
  ///
  /// # Errors
  ///
  /// Returns an error for a tree, spawn, recording or session that does not open, or a loop that faults or stops
  /// before the recording's end.
  pub(crate) fn run(
    tree: &GameTreeOptions,
    replay: &GameReplayPlan,
    directories: &GameDirectories,
  ) -> XrfResult<GameExit> {
    let request: GameLoadRequest = replay.read_start(tree.read_root()?, true, false)?;
    let mut server: GameServer<()> = GameHeadlessServer::create(tree, directories)?;

    server.start(request, true);

    loop {
      server.wait(Self::VERDICT_WAIT);
      server.pump()?;

      for notice in server.take_notices() {
        if let GameServerNotice::Replayed(verdict) = notice {
          return Ok(GameExit::from(GameRunEnd::Replayed(verdict)));
        }
      }
    }
  }
}
