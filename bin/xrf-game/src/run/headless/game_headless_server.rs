use std::sync::Arc;
use std::task::Waker;

use xrf_build_info::build_info;
use xrf_error::XrfResult;
use xrf_game_movement::MovementMode;
use xrf_game_server::GameServer;
use xrf_job::ExecutionRequest;
use xrf_streaming::LoadWorkers;

use crate::directories::game_directories::GameDirectories;
use crate::launch::game_tree_options::GameTreeOptions;

/// Creates the server of a run with no window.
pub(crate) struct GameHeadlessServer;

impl GameHeadlessServer {
  /// Creates a server of games on `tree`, waking nothing but its own waits, keeping levels' collision in the game's
  /// caches as a windowed run does.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found, or the pool cannot be built.
  pub(crate) fn create(tree: &GameTreeOptions, directories: &GameDirectories) -> XrfResult<GameServer<()>> {
    let workers: LoadWorkers = LoadWorkers::new(Arc::new(ExecutionRequest::Auto.resolve().build_pool()?));
    let server: GameServer<()> = GameServer::new(
      tree.read_root()?,
      MovementMode::default(),
      build_info!(),
      workers,
      Waker::noop().clone(),
    );

    Ok(match directories.open_cache(tree.is_caching) {
      Some(cache) => server.with_cache(&cache),
      None => server,
    })
  }
}
