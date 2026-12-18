use std::sync::Arc;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::StateHasher;
use xrf_game_collision::Obstacles;
use xrf_game_graph::{GameGraph, GameGraphLevel};
use xrf_game_navigation::NavigationGrid;
use xrf_game_state::{GameLadders, GameLevelMap, GameLevelState};
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelAiFile, LevelAiNodes, LevelCformGeometry};
use xrf_physics::{PhysicsLevel, PhysicsWorld};

use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;

/// Reads the simulated part of a level by name, beside the loop: its physics world and navigation grid, on the game
/// graph level of that name, with its ladders from the spawn. A game's start reads its first level's parts under its
/// own load stages; a level change, live or replayed, reads every later one here. Cheap to clone, so a travel thread
/// takes its own.
#[derive(Clone)]
pub(crate) struct GameLevelLoader {
  host: Arc<GameHost>,
  graph: Arc<GameGraph>,
  ladders: Arc<GameLadders>,
}

impl GameLevelLoader {
  pub(crate) fn new(host: Arc<GameHost>, graph: Arc<GameGraph>, ladders: Arc<GameLadders>) -> Self {
    Self { host, graph, ladders }
  }

  pub(crate) fn get_host(&self) -> &Arc<GameHost> {
    &self.host
  }

  pub(crate) fn get_graph(&self) -> &GameGraph {
    &self.graph
  }

  /// Finds the game graph level `name`, ignoring case, as the console names it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the graph's levels when it has none of that name.
  pub(crate) fn find_level(&self, name: &str) -> XrfResult<&GameGraphLevel> {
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

  /// Reads level `name`'s physics world and navigation grid at once.
  ///
  /// # Errors
  ///
  /// Returns an error for a level the graph lacks, or a collision or AI map that does not read.
  pub(crate) fn read_state(&self, name: &str) -> XrfResult<GameLevelState> {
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

  /// Reads the physics world of `level_name` with a mesh per game material, the meshes built across the pool. A large
  /// level takes under half a second on 12 cores, so it is built in parallel with the rest.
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
