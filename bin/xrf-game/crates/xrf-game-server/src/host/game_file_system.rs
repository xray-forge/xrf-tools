use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use xrf_chunk::{ChunkReader, InMemoryChunkDataSource};
use xrf_dltx::DltxDialect;
use xrf_engine_target::{XrayEngine, XrayEngineChoice, XrayEngineDetector, XrayEngineResolution};
use xrf_error::{XrfError, XrfResult};
use xrf_game_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_state::GameSpawn;
use xrf_gamemtl::GameMtlFile;
use xrf_level::LevelAiFile;
use xrf_level_source::LevelSource;
use xrf_ltx::LtxDialect;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_spawn::{SpawnFile, SpawnHeaderChunk, SpawnPatrolsChunk};
use xrf_vfs::{
  XrayAssetType, XrayCachePolicy, XrayDirectoryListing, XrayMountMode, XrayRoots, XraySearch, XrayVfs, XrayVfsHost,
};

use crate::host::game_configs::GameConfigs;

/// Mounted X-Ray game tree: roots mounted as the tools mount them (installation, volumes or loose files), the file
/// system host for every read, and the target engine.
pub struct GameFileSystem {
  roots: XrayRoots,
  host: Arc<XrayVfsHost>,
  engine: XrayEngineResolution,
}

impl GameFileSystem {
  /// File cache budget, counting values still held. A game's held models alone pass 64 MiB, and the animation files
  /// every creature shares must fit beside them, else each visual naming one parses it again. A full tree's start
  /// retains about 430 MB of source; reaching the budget is warned of.
  const CACHE_BUDGET: u64 = 1024 * 1024 * 1024;

  /// Directory of the spawns a new game starts from, each placing its objects on every level.
  const SPAWNS_DIRECTORY: &'static str = "spawns";

  /// Spawn file extension.
  const SPAWN_EXTENSION: &'static str = "spawn";

  /// Longest spawn name in characters.
  const LONGEST_SPAWN_NAME: usize = 128;

  /// Config directory.
  const CONFIGS_DIRECTORY: &'static str = "configs";

  /// Directory of the definition files, beside the configs, which no reader of X-Ray's configs looks into: they are
  /// LTX by the text alone.
  const DEFINITIONS_DIRECTORY: &'static str = "definitions";

  /// Definition file extension.
  const DEFINITION_EXTENSION: &'static str = "ltx";

  /// Mounts the tree at `root`, detecting its kind and engine, and logs the engine found.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be mounted or searched.
  pub fn mount(root: &Path) -> XrfResult<Self> {
    xrf_profiler::scope!("load tree");
    let roots: XrayRoots = XrayRoots::one(root.to_path_buf(), XrayMountMode::Auto);
    let policy: XrayCachePolicy = XrayCachePolicy::configs()
      .with(XrayAssetType::Ogf)
      // Creatures share a few animation files, parsed once for every visual naming them.
      .with(XrayAssetType::Omf)
      .with(XrayAssetType::Thm)
      .with_budget(Self::CACHE_BUDGET)
      .with_full_warning();
    let host: Arc<XrayVfsHost> = Arc::new(XrayVfsHost::new(XrayVfs::new().with_cache_policy(policy)));
    let search: XraySearch = host.search(&roots)?;
    let engine: XrayEngineResolution = XrayEngineChoice::Auto
      .resolve(|| XrayEngineDetector::detect(&roots, |logical_path| search.read(logical_path).ok()));

    log::info!("Game tree {} mounted, engine {:?}", root.display(), engine.engine);

    Ok(Self { roots, host, engine })
  }

  pub fn get_roots(&self) -> &XrayRoots {
    &self.roots
  }

  pub fn get_host(&self) -> &Arc<XrayVfsHost> {
    &self.host
  }

  pub(crate) fn get_engine(&self) -> &XrayEngineResolution {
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

  /// Returns the config dialect: DLTX for a tree targeting the extended engine, else standard.
  pub(crate) fn get_dialect(&self) -> Arc<dyn LtxDialect> {
    DltxDialect::select(self.engine.engine == XrayEngine::Extended)
  }

  /// Returns why `name` names no spawn, if so: empty, too long, or more than a name, as a path or an extension, since a
  /// spawn is read only from the tree's `spawns` directory.
  pub fn check_spawn_name(name: &str) -> Option<String> {
    let length: usize = name.chars().count();

    if name.trim().is_empty() {
      return Some(String::from("name the spawn to start, as 'all'"));
    }

    if length > Self::LONGEST_SPAWN_NAME {
      return Some(format!(
        "the spawn name is {length} characters long, past the {}",
        Self::LONGEST_SPAWN_NAME
      ));
    }

    name
      .contains(['\\', '/', ':', '.'])
      .then(|| format!("'{name}' is no spawn name: give the name alone, as 'all' for spawns\\all.spawn"))
  }

  /// Reads a new game's start from spawn `name` (`spawns\<name>.spawn`) in one pass: every placed object with its
  /// level, skipping unreadable ones, plus the game graph and patrols.
  ///
  /// # Errors
  ///
  /// Returns an error when `name` is no spawn name, or the spawn is missing or its chunks or graph do not read.
  pub(crate) fn read_spawn(&self, name: &str) -> XrfResult<GameSpawn> {
    if let Some(reason) = Self::check_spawn_name(name) {
      return Err(XrfError::invalid(reason));
    }

    let bytes: Vec<u8> =
      self
        .search()?
        .read(&format!("{}\\{name}.{}", Self::SPAWNS_DIRECTORY, Self::SPAWN_EXTENSION))?;
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_vec(bytes)?.read_children()?;

    Ok(GameSpawn {
      guid: ChunkReader::find_required_by_id(&chunks, SpawnHeaderChunk::CHUNK_ID)?
        .read_xr::<SpawnHeaderChunk>()?
        .guid,
      placed: SpawnFile::read_objects_from_chunks(&chunks)?,
      graph: GameGraph::of_spawn(&SpawnFile::read_graphs_from_chunks(&chunks)?)?,
      patrols: GamePatrols::of_spawn(
        &ChunkReader::find_required_by_id(&chunks, SpawnPatrolsChunk::CHUNK_ID)?.read_xr::<SpawnPatrolsChunk>()?,
      ),
    })
  }

  /// Opens the `configs` in the tree's dialect, resolving `system.ltx`, and logs how long that took.
  ///
  /// # Errors
  ///
  /// Returns an error when the configs cannot be searched or `system.ltx` does not resolve.
  pub fn open_configs(&self) -> XrfResult<GameConfigs> {
    let opened: Instant = Instant::now();
    let configs: GameConfigs = GameConfigs::open(LtxProject::open_lean_at_search_opt(
      self.roots.describe(),
      &self.search()?,
      Some(Self::CONFIGS_DIRECTORY),
      LtxProjectOptions::default().with_dialect(self.get_dialect()),
    )?)?;

    log::info!("Configs opened, system.ltx resolved, in {:.1?}", opened.elapsed());

    Ok(configs)
  }

  /// Reads every definition file of the tree, however deep under `definitions`, as the one layer a tree is; empty for
  /// a tree with none.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched or a file cannot be read.
  pub(crate) fn read_definitions(&self) -> XrfResult<DefinitionLayer> {
    let search: XraySearch = self.search()?;
    let mut layer: DefinitionLayer = DefinitionLayer::default();
    let mut directories: Vec<String> = vec![String::from(Self::DEFINITIONS_DIRECTORY)];

    while let Some(directory) = directories.pop() {
      let listing: XrayDirectoryListing = search.list_children(&directory)?;

      directories.extend(listing.directories.iter().map(|name| format!("{directory}\\{name}")));

      for asset in &listing.files {
        let path: &str = asset.get_logical_path().as_str();

        if path
          .rsplit_once('.')
          .is_some_and(|(_, extension)| extension == Self::DEFINITION_EXTENSION)
        {
          layer.files.push(DefinitionSource {
            path: String::from(path),
            bytes: search.read_asset(asset)?,
          });
        }
      }
    }

    Ok(layer)
  }

  /// Reads the AI map of level `name` (`levels\<name>\level.ai`) as its bytes, from the first search path holding it;
  /// `None` for a level without one.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched, or the map is refused or does not read.
  pub(crate) fn read_ai_map(&self, name: &str) -> XrfResult<Option<Vec<u8>>> {
    Self::create_level_source(name).read_optional_file(&self.search()?, LevelAiFile::FILE_NAME)
  }

  /// Returns where level `name` of the tree is read from, `levels\<name>`, which every read of its files goes through.
  pub(crate) fn create_level_source(name: &str) -> LevelSource {
    LevelSource::Asset {
      logical_path: format!("{}\\{name}", LevelSource::LEVELS_DIRECTORY),
    }
  }

  /// Reads the game material library (`gamemtl.xr`) that level faces name materials in.
  ///
  /// # Errors
  ///
  /// Returns an error when the library is missing or does not parse.
  pub(crate) fn read_materials(&self) -> XrfResult<GameMtlFile> {
    GameMtlFile::read_from_bytes(self.search()?.read(GameMtlFile::FILE_NAME)?)
  }
}
