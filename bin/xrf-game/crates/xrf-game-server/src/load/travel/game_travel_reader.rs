use std::sync::Arc;
use std::task::Waker;

use xrf_error::XrfResult;
use xrf_game_graph::GraphLevel;
use xrf_game_state::{GameLevelEntry, GameLevelState, GameState};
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

/// Reader of the level a game moves to: its session, AI map and physics, then the parts `P` that show it.
pub(crate) struct GameTravelReader<P: GameLoadParts> {
  pub(crate) levels: GameLevelLoader,
  pub(crate) host: Arc<P::Host>,
  pub(crate) name: String,
  pub(crate) workers: LoadWorkers,
  pub(crate) progress: Arc<GameLoadProgress>,
  /// Waker of the runner, used once the level is read.
  pub(crate) waker: Waker,
}

impl<P: GameLoadParts> GameTravelReader<P> {
  /// Starts reading the level at critical priority.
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

  /// Reads level `name` with its simulated part, and the parts that show it through `host`, on `pool`. The AI map and
  /// the level's own definitions read beside the level, whose collision form the physics then shares.
  fn read(
    levels: &GameLevelLoader,
    host: &P::Host,
    name: String,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
  ) -> XrfResult<GameTravelLevel<P>> {
    let graph_level: &GraphLevel = levels.find_level(&name)?;
    let game: &GameHost = levels.get_host();
    let tree: &GameFileSystem = game.get_file_system();
    let (opened, (map, contents)) = pool.join(
      || -> XrfResult<(GameLevel, PhysicsWorld)> {
        let level: GameLevel = progress.run(GameLoadStage::Level, || {
          xrf_profiler::scope!("travel level");
          GameLevel::open(game, &name, pool)
        })?;
        let physics: PhysicsWorld = progress.run(GameLoadStage::Physics, || {
          GameLevelLoader::read_physics(game, &level, &name)
        })?;

        Ok((level, physics))
      },
      || {
        pool.join(
          || GameLevelLoader::read_map(game, &name),
          || GameLevelLoader::read_contents(game, graph_level),
        )
      },
    );
    let (level, physics): (GameLevel, PhysicsWorld) = opened?;
    // A simulated part that does not read ends the change before the view parts are read.
    let state: GameLevelState = levels.create_state(graph_level, physics, map?, contents?);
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
