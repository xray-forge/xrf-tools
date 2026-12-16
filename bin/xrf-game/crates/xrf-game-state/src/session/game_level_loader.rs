use std::sync::Arc;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::StateHasher;
use xrf_game_collision::Obstacles;
use xrf_game_graph::{GameGraph, GameGraphLevel};
use xrf_game_navigation::NavigationGrid;
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_level::{LevelAiFile, LevelAiNodes, LevelCformGeometry};
use xrf_physics::{PhysicsLevel, PhysicsWorld};

use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::spawn::game_ladders::GameLadders;
use crate::state::level::game_level_entry::GameLevelEntry;
use crate::state::level::game_level_map::GameLevelMap;
use crate::state::level::game_level_state::GameLevelState;

/// Reads the simulated part of a level by name, beside the loop: its physics world and navigation grid, on the game
/// graph level of that name, with its ladders from the spawn, and the visuals the caches read through on it. A game's
/// start reads its first level's parts under its own load stages; a level change and a replay that changes levels
/// read every later one here. Cheap to clone, so a travel thread takes its own.
#[derive(Clone)]
pub struct GameLevelLoader {
  host: Arc<GameHost>,
  graph: Arc<GameGraph>,
  ladders: Arc<GameLadders>,
  /// The game's pool, which a level opened for its visuals alone fans its reads out on.
  pool: Arc<ThreadPool>,
}

impl GameLevelLoader {
  pub(crate) fn new(
    host: Arc<GameHost>,
    graph: Arc<GameGraph>,
    ladders: Arc<GameLadders>,
    pool: Arc<ThreadPool>,
  ) -> Self {
    Self {
      host,
      graph,
      ladders,
      pool,
    }
  }

  pub fn get_host(&self) -> &Arc<GameHost> {
    &self.host
  }

  pub fn get_graph(&self) -> &GameGraph {
    &self.graph
  }

  /// Finds the game graph level `name`, ignoring case, as the console names it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the graph's levels when it has none of that name.
  pub fn find_level(&self, name: &str) -> XrfResult<&GameGraphLevel> {
    self.graph.find_level(name).ok_or_else(|| {
      let levels: Vec<&str> = self
        .graph
        .get_levels()
        .iter()
        .map(|level| level.name.as_str())
        .collect();

      XrfError::invalid(format!(
        "the game graph has no level '{name}'; it has {}",
        levels.join(", ")
      ))
    })
  }

  /// Opens level `name` and reads its state at once, ready for the loop to enter: for a replay, which builds each
  /// level it enters as its file is read, before any is drawn. A travel that draws the level enters the state read by
  /// [`Self::read_state`] with the visuals of the level it opened for the world (`GameLevelEntry::new`).
  ///
  /// # Errors
  ///
  /// Returns an error for a level the graph or the tree lacks, or a collision or AI map that does not read.
  pub fn load(&self, name: &str) -> XrfResult<GameLevelEntry> {
    let tree: &GameFileSystem = self.host.get_file_system();
    let (opened, level): (XrfResult<GameLevel>, XrfResult<GameLevelState>) =
      xrf_job::parallel::join(|| GameLevel::open(tree, name, &self.pool), || self.read_state(name));
    let level: GameLevelState = level?;

    Ok(GameLevelEntry::new(level, opened?.create_visuals(tree)))
  }

  /// Reads level `name`'s physics world and navigation grid at once.
  ///
  /// # Errors
  ///
  /// Returns an error for a level the graph lacks, or a collision or AI map that does not read.
  pub fn read_state(&self, name: &str) -> XrfResult<GameLevelState> {
    xrf_profiler::scope!("load level state");

    let level: &GameGraphLevel = self.find_level(name)?;
    let tree: &GameFileSystem = self.host.get_file_system();
    let (physics, map): (XrfResult<PhysicsWorld>, XrfResult<GameLevelMap>) = xrf_job::parallel::join(
      || Self::read_physics(tree, &level.name, self.host.get_materials()),
      || Self::read_map(tree, &level.name),
    );
    let map: GameLevelMap = map?;

    Ok(GameLevelState {
      name: level.name.clone(),
      physics: physics?,
      obstacles: Obstacles::default(),
      graph_level: Some(level.id),
      navigation_grid: map.grid,
      identity: map.identity,
      ladders: self.ladders.get(Some(level.id)),
      entered: 0,
    })
  }

  /// Reads the physics world of `level_name` with a mesh per game material. It takes a second or two for a large level,
  /// so it is built in parallel with the rest.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's collision does not read or build.
  pub(crate) fn read_physics(
    tree: &GameFileSystem,
    level_name: &str,
    materials: &GameMtlFile,
  ) -> XrfResult<PhysicsWorld> {
    let started: Instant = Instant::now();
    let collision: LevelCformGeometry = tree.read_collision(level_name)?;
    let level: PhysicsLevel = PhysicsLevel::of_cform(&collision, materials)?;
    let world: PhysicsWorld = PhysicsWorld::with_level(&level)?;

    log::info!(
      "Physics: '{level_name}' has {} faces, {} passable left out, {} too thin dropped, built in {:.1?}",
      collision.get_faces().len(),
      level.get_passable(),
      level.get_dropped(),
      started.elapsed()
    );

    Ok(world)
  }

  /// Reads the AI map of `level_name` (`levels\<name>\level.ai`): its navigation grid, as the level viewer reads it
  /// for drawing, and the level's identity, the hash of the map's bytes; no grid and identity 0 for a level without
  /// one.
  ///
  /// # Errors
  ///
  /// Returns an error when the map is present but unreadable.
  pub(crate) fn read_map(tree: &GameFileSystem, level_name: &str) -> XrfResult<GameLevelMap> {
    let started: Instant = Instant::now();
    let Some(bytes) = tree.read_ai_map(level_name)? else {
      log::info!("Navigation grid: '{level_name}' has no AI map, so creatures walk toward their targets' heights");

      return Ok(GameLevelMap {
        grid: None,
        identity: 0,
      });
    };
    let identity: u64 = {
      let mut hasher: StateHasher = StateHasher::default();

      hasher.write_bytes(&bytes);
      hasher.get_hash()
    };
    let unread = |error: XrfError| {
      GameFileSystem::create_level_source(level_name).create_read_error(LevelAiFile::FILE_NAME, &error)
    };
    let (file, nodes): (LevelAiFile, LevelAiNodes) = LevelAiFile::read_with_nodes_from_bytes(bytes).map_err(unread)?;
    let grid: NavigationGrid = NavigationGrid::new(file.header, nodes).map_err(unread)?;

    log::info!(
      "Navigation grid: '{level_name}' has {} AI map nodes, {:.1} MB kept, read in {:.1?}",
      grid.get_node_count(),
      grid.get_size() as f64 / 1_048_576.0,
      started.elapsed()
    );

    Ok(GameLevelMap {
      grid: Some(grid),
      identity,
    })
  }
}
