use std::sync::Arc;
use std::task::Waker;
use std::time::Duration;

use rayon::ThreadPool;
use xrf_build_info::build_info;
use xrf_error::XrfResult;
use xrf_game_presentation::GameRunEnd;
use xrf_game_server::{GameServer, GameServerNotice};
use xrf_game_state::GameLoadRequest;
use xrf_job::ExecutionRequest;

use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::run::game_run::GameRun;

impl GameRun {
  /// Longest wait for the server's news before a replay's run looks again: the loop wakes its reader after publishing
  /// a frame, before its observer sets the verdict, so the wake of a recording's last tick can come before it.
  const VERDICT_WAIT: Duration = Duration::from_millis(50);

  /// Creates the server of a run with no window on `plan`'s tree, waking nothing but its own waits.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found, or the pool cannot be built.
  pub(crate) fn create_headless_server(plan: &GameLaunchPlan) -> XrfResult<GameServer<()>> {
    let pool: Arc<ThreadPool> = Arc::new(ExecutionRequest::Auto.resolve().build_pool()?);

    Ok(GameServer::new(
      plan.read_tree()?,
      plan.run.get_mode(),
      build_info!(),
      pool,
      Waker::noop().clone(),
    ))
  }

  /// Replays `replay` to its end on `plan`'s tree with nothing presenting it (`verify`): its game opened and run by the
  /// server every run plays on, until the replay's verdict, however long the recording is.
  ///
  /// # Errors
  ///
  /// Returns an error for a tree, spawn, recording or session that does not open, or a loop that faults or stops
  /// before the recording's end.
  pub(crate) fn run_headless(plan: &GameLaunchPlan, replay: &GameReplayPlan) -> XrfResult<GameRunEnd> {
    let request: GameLoadRequest = replay.read_start(plan.read_tree()?, true, false)?;
    let mut server: GameServer<()> = Self::create_headless_server(plan)?;

    server.start(request, true)?;

    loop {
      server.wait(Self::VERDICT_WAIT);
      server.pump()?;

      for notice in server.take_notices() {
        if let GameServerNotice::Replayed(verdict) = notice {
          return Ok(GameRunEnd::Replayed(verdict));
        }
      }
    }
  }
}
