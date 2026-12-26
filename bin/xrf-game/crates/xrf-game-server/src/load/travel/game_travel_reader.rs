use std::sync::Arc;
use std::task::Waker;

use xrf_error::XrfResult;
use xrf_game_graph::GameGraphLevel;
use xrf_game_state::{GameLevelEntry, GameLevelMap, GameLevelState, GameState};
use xrf_job::parallel::ThreadPool;
use xrf_physics::PhysicsWorld;
use xrf_streaming::{LoadPriority, LoadWorkers};

use crate::flow::game_server_entered::GameServerEntered;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_task::GameLoadTask;
use crate::load::travel::game_travel_level::GameTravelLevel;
use crate::session::game_level_loader::GameLevelLoader;

/// Reads the level a game travels to, once started, as a load of its own: the level for the world beside its AI map,
/// then the level's physics over its collision form; the simulated part these make is entered with the visuals of the
/// level read for the world, then what the parts `P` show it by.
pub(crate) struct GameTravelReader<P: GameLoadParts> {
  pub(crate) levels: GameLevelLoader,
  pub(crate) host: Arc<P::Host>,
  pub(crate) name: String,
  pub(crate) workers: LoadWorkers,
  pub(crate) progress: Arc<GameLoadProgress>,
  /// Wakes the runner once the level is read.
  pub(crate) waker: Waker,
}

impl<P: GameLoadParts> GameTravelReader<P> {
  /// Starts reading the level, ahead of every load waiting that is not as urgent.
  pub(crate) fn start(self) -> GameLoadTask<XrfResult<GameTravelLevel<P>>> {
    let Self {
      levels,
      host,
      name,
      workers,
      progress,
      waker,
    } = self;
    let reader: LoadWorkers = workers.clone();

    GameLoadTask::submit(&workers, LoadPriority::Critical, waker, move |tell| {
      tell(Self::read(&levels, &host, name, reader.get_pool(), &progress));
    })
  }

  /// Reads level `name` for the world, shown through the parts' run `host`, and its simulated part on `pool`: the level
  /// beside its AI map, then its physics over the level's collision form, which the level's own reads share. The part
  /// reads its visuals through the level read for the world, which draws them.
  fn read(
    levels: &GameLevelLoader,
    host: &P::Host,
    name: String,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
  ) -> XrfResult<GameTravelLevel<P>> {
    let graph_level: &GameGraphLevel = levels.find_level(&name)?;
    let game: &GameHost = levels.get_host();
    let tree: &GameFileSystem = game.get_file_system();
    let (opened, map): (XrfResult<(GameLevel, PhysicsWorld)>, XrfResult<GameLevelMap>) = pool.join(
      || {
        let level: GameLevel = progress.run(GameLoadStage::Level, || {
          xrf_profiler::scope!("travel level");
          GameLevel::open(game, &name, pool)
        })?;
        let physics: PhysicsWorld = progress.run(GameLoadStage::Physics, || {
          GameLevelLoader::read_physics(game, &level, &name)
        })?;

        Ok((level, physics))
      },
      || GameLevelLoader::read_map(tree, &name),
    );
    let (level, physics): (GameLevel, PhysicsWorld) = opened?;
    // A simulated part that does not read ends the change before the level's shown parts are read for nothing.
    let state: GameLevelState = levels.create_state(graph_level, physics, map?);
    let entry: GameLevelEntry = GameLevelEntry::new(state, level.create_visuals(tree));

    Ok(GameTravelLevel {
      entry,
      entered: GameServerEntered {
        name,
        level: P::read_level(host, tree, &level, pool),
        environment: level.get_environment().cloned(),
        heading: GameState::ARRIVAL_HEADING,
      },
    })
  }
}
