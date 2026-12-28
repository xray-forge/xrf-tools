use std::path::Path;

use xray_level::{LevelAiFile, LevelAiNodes, LevelGameFile};
use xray_spawn::{AlifeObject, GraphCrossTableCell, LevelSpawnFile, SpawnSectionClasses};
use xrf_error::{XrfError, XrfResult};

use crate::game_spawn::game_spawn_level::GameSpawnLevel;
use crate::gamedata::spawn_game_level::SpawnGameLevel;
use crate::gamedata::spawn_level_source::SpawnLevelSource;
use crate::graph::spawn_graph_points::SpawnGraphPoints;
use crate::graph::spawn_level_game_graph::SpawnLevelGameGraph;
use crate::map::spawn_ai_map::SpawnAiMap;
use crate::map::spawn_cross_table::SpawnCrossTable;
use crate::merge::spawn_merge_level::SpawnMergeLevel;

/// Files of a level, with the parts `CGameGraphBuilder` builds from one level alone: graph points, cross table and game
/// graph.
pub struct SpawnLevelFiles {
  map: SpawnAiMap,
  /// Typed objects of `level.spawn`.
  objects: Vec<AlifeObject>,
  game: Option<LevelGameFile>,
  points: SpawnGraphPoints,
  graph: SpawnLevelGameGraph,
  cells: Vec<GraphCrossTableCell>,
}

impl SpawnLevelFiles {
  /// Returns whether a directory holds `level.ai`, `level.spawn` and `level.game`.
  pub fn is_complete(directory: &Path) -> bool {
    [
      LevelAiFile::FILE_NAME,
      LevelSpawnFile::FILE_NAME,
      LevelGameFile::FILE_NAME,
    ]
    .iter()
    .all(|file| directory.join(file).is_file())
  }

  /// Reads the level `name` from its directory and builds its graph. A level without `level.game` has no patrols.
  ///
  /// # Errors
  ///
  /// Returns an error naming the level when a file does not read or its graph cannot be built, for example when no AI
  /// map path joins neighbouring graph points.
  pub fn read(directory: &Path, name: &str, classes: &SpawnSectionClasses) -> XrfResult<Self> {
    Self::read_unnamed(directory, classes).map_err(|error| Self::name_error(name, &error))
  }

  /// Reads the level from files in memory, as [`Self::read`] does from a directory.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read`] does.
  pub fn read_from_source(source: SpawnLevelSource, classes: &SpawnSectionClasses) -> XrfResult<Self> {
    let name: String = source.name;

    LevelAiFile::read_with_nodes_from_bytes(source.ai_map)
      .and_then(|(file, nodes)| {
        Self::of_level(
          &file,
          &nodes,
          &LevelSpawnFile::read_from_bytes(source.spawn)?,
          source.game.map(LevelGameFile::read_from_bytes).transpose()?,
          classes,
        )
      })
      .map_err(|error| Self::name_error(&name, &error))
  }

  /// Returns the objects of a spawn list in order, typed by the classes `classes` gives their sections.
  ///
  /// # Errors
  ///
  /// Returns an error when a packet does not read as its class.
  pub fn read_objects(spawn: &LevelSpawnFile, classes: &SpawnSectionClasses) -> XrfResult<Vec<AlifeObject>> {
    spawn
      .objects
      .iter()
      .map(|packet| packet.read_alife_object_by(classes))
      .collect()
  }

  /// Returns the build input of this level with its entry in the game's level list.
  pub fn get_input(&self, level: &SpawnGameLevel) -> GameSpawnLevel<'_> {
    GameSpawnLevel {
      merge: SpawnMergeLevel {
        section: level.section.clone(),
        name: level.name.clone(),
        caption: level.caption.clone(),
        id: level.id,
        offset: level.offset,
        map: &self.map,
        points: &self.points.points,
        graph: &self.graph,
        cells: &self.cells,
      },
      objects: &self.objects,
      game: self.game.as_ref(),
      removed: &self.points.removed,
    }
  }

  fn read_unnamed(directory: &Path, classes: &SpawnSectionClasses) -> XrfResult<Self> {
    let (file, nodes) = LevelAiFile::read_with_nodes_from_path(&directory.join(LevelAiFile::FILE_NAME))?;
    let spawn: LevelSpawnFile = LevelSpawnFile::read_from_path(&directory.join(LevelSpawnFile::FILE_NAME))?;
    let game_path = directory.join(LevelGameFile::FILE_NAME);
    let game: Option<LevelGameFile> = game_path
      .is_file()
      .then(|| LevelGameFile::read_from_path(&game_path))
      .transpose()?;

    Self::of_level(&file, &nodes, &spawn, game, classes)
  }

  /// Adds the level's name to `error`.
  fn name_error(name: &str, error: &XrfError) -> XrfError {
    XrfError::invalid(format!("Level {name}: {error}"))
  }

  /// Builds the graph points, cross table and game graph of a level.
  fn of_level(
    file: &LevelAiFile,
    nodes: &LevelAiNodes,
    spawn: &LevelSpawnFile,
    game: Option<LevelGameFile>,
    classes: &SpawnSectionClasses,
  ) -> XrfResult<Self> {
    let map: SpawnAiMap = SpawnAiMap::new(file.header.clone(), nodes)?;
    let objects: Vec<AlifeObject> = Self::read_objects(spawn, classes)?;
    let points: SpawnGraphPoints = SpawnGraphPoints::read(&objects, &map);
    let nodes_of_points: Vec<u32> = points.points.iter().map(|point| point.node).collect();
    let cells: Vec<GraphCrossTableCell> = SpawnCrossTable::build(&map, &nodes_of_points)?;
    let graph: SpawnLevelGameGraph = SpawnLevelGameGraph::build(&map, &points.points, &cells)?;

    Ok(Self {
      map,
      objects,
      game,
      points,
      graph,
      cells,
    })
  }
}
