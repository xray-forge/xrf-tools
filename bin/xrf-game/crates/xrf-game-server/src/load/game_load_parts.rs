use xrf_error::XrfResult;
use xrf_game_state::{GameDefinitions, GameSpawnStart};
use xrf_job::parallel::ThreadPool;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;

/// What a run showing the game reads beside each load, on the load's own threads, so its parts are ready with the
/// simulation's: the run's host once, the level's loading picture, what a new game starts with and what a level is
/// shown by. `()` is the run with no view, which reads nothing.
pub trait GameLoadParts: 'static {
  /// Whether the run shows each load in a view.
  const HAS_VIEW: bool;

  /// Kept for every game and level of the run.
  type Host: Send + Sync + 'static;
  /// Shown while a level loads.
  type Picture: Send + 'static;
  /// Read from a new game's spawn before the simulation takes it.
  type Start: Send + 'static;
  /// What a level opened for the simulation is shown by.
  type Level: Send + 'static;

  /// Reads the run's host from `tree`, its `configs` and `definitions`, beside the simulation's material library.
  ///
  /// # Errors
  ///
  /// Returns an error when a part the run cannot go without does not read.
  fn read_host(tree: &GameFileSystem, configs: &GameConfigs, definitions: &GameDefinitions) -> XrfResult<Self::Host>;

  /// Reads the picture shown while `level` of `tree` loads, chosen by `seed`; `None` when there is none.
  fn read_picture(tree: &GameFileSystem, level: &str, seed: u64) -> Option<Self::Picture>;

  /// Reads a new game's start from the run's `game` host and `spawn` as placed, before the simulation's read takes it.
  ///
  /// # Errors
  ///
  /// Returns an error when a part the game cannot start without does not read.
  fn read_start(game: &GameHost, spawn: &GameSpawnStart) -> XrfResult<Self::Start>;

  /// Reads what `level`, opened for the simulation from `tree`, is shown by through the run's `host`, on `pool`.
  fn read_level(host: &Self::Host, tree: &GameFileSystem, level: &GameLevel, pool: &ThreadPool) -> Self::Level;
}

/// A run with no view reads no part beside its loads.
impl GameLoadParts for () {
  const HAS_VIEW: bool = false;

  type Host = ();
  type Picture = ();
  type Start = ();
  type Level = ();

  fn read_host(_: &GameFileSystem, _: &GameConfigs, _: &GameDefinitions) -> XrfResult<Self::Host> {
    Ok(())
  }

  fn read_picture(_: &GameFileSystem, _: &str, _: u64) -> Option<Self::Picture> {
    None
  }

  fn read_start(_: &GameHost, _: &GameSpawnStart) -> XrfResult<Self::Start> {
    Ok(())
  }

  fn read_level(_: &Self::Host, _: &GameFileSystem, _: &GameLevel, _: &ThreadPool) -> Self::Level {}
}
