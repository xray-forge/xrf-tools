use std::sync::Arc;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_game_collision::Obstacles;
use xrf_game_graph::{GameGraph, GameGraphLevel};
use xrf_game_navigation::NavigationGrid;
use xrf_game_objects::StateHasher;
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelAiFile, LevelAiNodes, LevelCformGeometry};
use xrf_level_source::LevelSource;
use xrf_physics::{PhysicsLevel, PhysicsWorld};

use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::session::game_ladders::GameLadders;
use crate::session::game_level_map::GameLevelMap;
use crate::state::game_level_entry::GameLevelEntry;
use crate::state::game_level_state::GameLevelState;

/// Reads the simulated part of a level by name, beside the loop: its physics world and navigation grid, on the game
/// graph level of that name, with its ladders from the spawn. A game's start reads its first level's parts under its
/// own load stages; a level change and a replay that changes levels read every later one here. Cheap to clone, so a
/// travel thread takes its own.
#[derive(Clone)]
pub struct GameLevelLoader {
  host: Arc<GameHost>,
  graph: Arc<GameGraph>,
  ladders: Arc<GameLadders>,
}

impl GameLevelLoader {
  pub(crate) fn new(host: Arc<GameHost>, graph: Arc<GameGraph>, ladders: Arc<GameLadders>) -> Self {
    Self { host, graph, ladders }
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

  /// Reads level `name`'s physics world and navigation grid at once, ready for the loop to enter.
  ///
  /// # Errors
  ///
  /// Returns an error for a level the graph lacks, or a collision or AI map that does not read.
  pub fn load(&self, name: &str) -> XrfResult<GameLevelEntry> {
    xrf_profiler::scope!("load level state");

    let level: &GameGraphLevel = self.find_level(name)?;
    let tree: &GameFileSystem = self.host.get_file_system();
    let (physics, map): (XrfResult<PhysicsWorld>, XrfResult<GameLevelMap>) = rayon::join(
      || Self::read_physics(tree, &level.name, self.host.get_materials()),
      || Self::read_map(tree, &level.name),
    );
    let map: GameLevelMap = map?;

    Ok(GameLevelEntry {
      level: GameLevelState {
        name: level.name.clone(),
        physics: physics?,
        obstacles: Obstacles::default(),
        graph_level: Some(level.id),
        navigation_grid: map.grid,
        identity: map.identity,
        ladders: self.ladders.get(Some(level.id)),
        entered: 0,
      },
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
    let source: LevelSource = LevelSource::Asset {
      logical_path: format!("{}\\{level_name}", LevelSource::LEVELS_DIRECTORY),
    };
    let Some(bytes) = source.read_optional_file(&tree.search()?, LevelAiFile::FILE_NAME)? else {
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
    let (file, nodes): (LevelAiFile, LevelAiNodes) = LevelAiFile::read_with_nodes_from_bytes(bytes)
      .map_err(|error| source.create_read_error(LevelAiFile::FILE_NAME, &error))?;
    let grid: NavigationGrid = NavigationGrid::new(file.header, nodes)
      .map_err(|error| source.create_read_error(LevelAiFile::FILE_NAME, &error))?;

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
