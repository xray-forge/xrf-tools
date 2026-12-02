use std::path::Path;
use std::sync::Arc;

use xrf_chunk::{ChunkReader, InMemoryChunkDataSource};
use xrf_dltx::DltxDialect;
use xrf_engine_target::{XrayEngine, XrayEngineChoice, XrayEngineDetector, XrayEngineResolution};
use xrf_error::XrfResult;
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelCformFile, LevelCformGeometry};
use xrf_level_source::{LevelEntry, LevelSource};
use xrf_ltx::LtxDialect;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_spawn::{SpawnFile, SpawnPatrolsChunk};
use xrf_vfs::{XrayAssetType, XrayCachePolicy, XrayMountMode, XrayRoots, XraySearch, XrayVfs, XrayVfsHost};

use crate::host::game_configs::GameConfigs;
use crate::session::game_spawn::GameSpawn;

/// Mounted X-Ray game tree: roots mounted as the tools mount them (installation, volumes or loose files), the file
/// system host for every read, and the target engine.
pub struct GameFileSystem {
  roots: XrayRoots,
  host: Arc<XrayVfsHost>,
  engine: XrayEngineResolution,
}

impl GameFileSystem {
  /// File cache budget, as in the desktop app.
  const CACHE_BUDGET: u64 = 64 * 1024 * 1024;

  /// Game spawn, placing a new game's objects on every level.
  const SPAWN_FILE: &'static str = "spawns\\all.spawn";

  /// Config folder.
  const CONFIGS_DIRECTORY: &'static str = "configs";

  /// Mounts the tree at `root`, detecting its kind and engine.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be mounted or searched.
  pub fn mount(root: &Path) -> XrfResult<Self> {
    let roots: XrayRoots = XrayRoots::one(root.to_path_buf(), XrayMountMode::Auto);
    let policy: XrayCachePolicy = XrayCachePolicy::configs()
      .with(XrayAssetType::Ogf)
      .with(XrayAssetType::Thm)
      .with_budget(Self::CACHE_BUDGET);
    let host: Arc<XrayVfsHost> = Arc::new(XrayVfsHost::new(XrayVfs::new().with_cache_policy(policy)));
    let search: XraySearch = host.search(&roots)?;
    let engine: XrayEngineResolution = XrayEngineChoice::Auto
      .resolve(|| XrayEngineDetector::detect(&roots, |logical_path| search.read(logical_path).ok()));

    Ok(Self { roots, host, engine })
  }

  pub fn get_roots(&self) -> &XrayRoots {
    &self.roots
  }

  pub fn get_host(&self) -> &Arc<XrayVfsHost> {
    &self.host
  }

  pub fn get_engine(&self) -> &XrayEngineResolution {
    &self.engine
  }

  /// Searches the tree as it stands.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub fn search(&self) -> XrfResult<XraySearch> {
    self.host.search(&self.roots)
  }

  /// Returns the config dialect: DLTX for extended engines (Anomaly), else standard.
  pub fn get_dialect(&self) -> Arc<dyn LtxDialect> {
    DltxDialect::select(self.engine.engine == XrayEngine::Extended)
  }

  /// Reads a new game's start from `spawns\all.spawn` in one pass: every placed object with its level, skipping
  /// unreadable ones, plus the game graph.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn is missing or its chunks or graph do not read.
  pub fn read_spawn(&self) -> XrfResult<GameSpawn> {
    let bytes: Vec<u8> = self.search()?.read(Self::SPAWN_FILE)?;
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_vec(bytes)?.read_children()?;

    Ok(GameSpawn {
      placed: SpawnFile::read_objects_from_chunks(&chunks)?,
      graph: GameGraph::of_spawn(&SpawnFile::read_graphs_from_chunks(&chunks)?)?,
      patrols: GamePatrols::of_spawn(
        &ChunkReader::find_required_by_id(&chunks, SpawnPatrolsChunk::CHUNK_ID)?.read_xr::<SpawnPatrolsChunk>()?,
      ),
    })
  }

  /// Opens the `configs` in the tree's dialect, resolving `system.ltx`.
  ///
  /// # Errors
  ///
  /// Returns an error when the configs cannot be searched or `system.ltx` does not resolve.
  pub fn open_configs(&self) -> XrfResult<GameConfigs> {
    GameConfigs::open(LtxProject::open_lean_at_search_opt(
      self.roots.describe(),
      &self.search()?,
      Some(Self::CONFIGS_DIRECTORY),
      LtxProjectOptions::default().with_dialect(self.get_dialect()),
    )?)
  }

  /// Reads the collision form of level `name` (`levels\<name>\level.cform`) for the physics world.
  ///
  /// # Errors
  ///
  /// Returns an error when the form is missing or does not parse.
  pub fn read_collision(&self, name: &str) -> XrfResult<LevelCformGeometry> {
    LevelCformFile::read_geometry_from_bytes(self.search()?.read(&format!(
      "{}\\{name}\\{}",
      LevelSource::LEVELS_DIRECTORY,
      LevelCformFile::FILE_NAME
    ))?)
  }

  /// Reads the game material library (`gamemtl.xr`) that level faces name materials in.
  ///
  /// # Errors
  ///
  /// Returns an error when the library is missing or does not parse.
  pub fn read_materials(&self) -> XrfResult<GameMtlFile> {
    GameMtlFile::read_from_bytes(self.search()?.read(GameMtlFile::FILE_NAME)?)
  }

  /// Lists the names of levels with geometry, in order.
  ///
  /// # Errors
  ///
  /// Returns an error when the levels cannot be listed.
  pub fn list_levels(&self) -> XrfResult<Vec<String>> {
    let mut names: Vec<String> = LevelEntry::list(&self.search()?)?
      .into_iter()
      .filter(|entry| entry.has_geometry)
      .map(|entry| entry.name)
      .collect();

    names.sort();

    Ok(names)
  }
}
