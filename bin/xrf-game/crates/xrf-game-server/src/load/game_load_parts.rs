use xrf_error::XrfResult;
use xrf_game_state::{GameDefinitions, GameWorldStart};
use xrf_job::parallel::ThreadPool;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;

/// Parts a run showing the game reads beside each load, on the load's own threads. `()` is a run with no view, which
/// reads nothing.
pub trait GameLoadParts: 'static {
  /// Whether the run shows its loads in a view.
  const HAS_VIEW: bool;

  /// Parts kept for every game and level of the run.
  type Host: Send + Sync + 'static;
  /// Picture shown while a level loads.
  type Picture: Send + 'static;
  /// Parts read from a new game's world before the simulation takes it.
  type Start: Send + 'static;
  /// Parts that show a level.
  type Level: Send + 'static;

  /// Reads the parts' host from `tree`, its `configs` and `definitions`.
  ///
  /// # Errors
  ///
  /// Returns an error when a part the run requires does not read.
  fn read_host(tree: &GameFileSystem, configs: &GameConfigs, definitions: &GameDefinitions) -> XrfResult<Self::Host>;

  /// Reads the picture shown while `level` of `tree` loads, chosen by `seed`, if any.
  fn read_picture(tree: &GameFileSystem, level: &str, seed: u64) -> Option<Self::Picture>;

  /// Reads the start parts of a new game from the `game` host and `world`, before the simulation takes the world.
  ///
  /// # Errors
  ///
  /// Returns an error when a part the game requires does not read.
  fn read_start(game: &GameHost, world: &GameWorldStart) -> XrfResult<Self::Start>;

  /// Reads the parts that show `level` of `tree`, through `host` and on `pool`.
  fn read_level(host: &Self::Host, tree: &GameFileSystem, level: &GameLevel, pool: &ThreadPool) -> Self::Level;
}

/// Run with no view, which reads no parts.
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

  fn read_start(_: &GameHost, _: &GameWorldStart) -> XrfResult<Self::Start> {
    Ok(())
  }

  fn read_level(_: &Self::Host, _: &GameFileSystem, _: &GameLevel, _: &ThreadPool) -> Self::Level {}
}
