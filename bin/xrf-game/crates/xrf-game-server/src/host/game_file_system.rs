use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use xray_gamemtl::GameMtlFile;
use xray_level::LevelAiFile;
use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_dltx::DltxDialect;
use xrf_engine_target::{XrayEngine, XrayEngineChoice, XrayEngineDetector, XrayEngineResolution};
use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::{LevelGraph, WorldGraph};
use xrf_game_state::LevelDefinitions;
use xrf_level_source::LevelSource;
use xrf_ltx::LtxDialect;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_model_definition::{ModelDefinitions, ModelSchemas};
use xrf_sound_definition::SoundDefinitions;
use xrf_text::EditDistance;
use xrf_vfs::{
  XrayAssetType, XrayCachePolicy, XrayDirectoryListing, XrayMountMode, XrayRoots, XraySearch, XrayVfs, XrayVfsHost,
};

use crate::host::game_configs::GameConfigs;

/// Mounted X-Ray game tree (an installation, volumes or loose files) with its target engine.
pub struct GameFileSystem {
  roots: XrayRoots,
  host: Arc<XrayVfsHost>,
  engine: XrayEngineResolution,
}

impl GameFileSystem {
  /// Budget of the file cache, counting values still held. A game's held models alone pass 64 MiB, and the shared
  /// animation files must fit beside them, or each visual parses them again. The start of a full tree retains about 430
  /// MB of source. Reaching the budget logs a warning.
  const CACHE_BUDGET: u64 = 1024 * 1024 * 1024;

  /// Directory of X-Ray's spawns, which only the import of definitions reads.
  const SPAWNS_DIRECTORY: &'static str = "spawns";

  /// Spawn file extension.
  const SPAWN_EXTENSION: &'static str = "spawn";

  /// Maximum length of a spawn name, in characters.
  const LONGEST_SPAWN_NAME: usize = 128;

  /// Config directory.
  const CONFIGS_DIRECTORY: &'static str = "configs";

  /// Directory of the definition files, beside the configs. No reader of X-Ray's configs looks into it.
  const DEFINITIONS_DIRECTORY: &'static str = "definitions";

  /// Directory of the levels' definitions. A file in it is read with all the others, and one in the directory of a
  /// level with that level alone.
  const LEVEL_DEFINITIONS_DIRECTORY: &'static str = "definitions\\levels";

  /// Definition file extension.
  const DEFINITION_EXTENSION: &'static str = "ltx";

  /// Mounts the tree at `root`, detecting its kind and engine.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be mounted or searched.
  pub fn mount(root: &Path) -> XrfResult<Self> {
    xrf_profiler::scope!("load tree");
    let roots: XrayRoots = XrayRoots::one(root.to_path_buf(), XrayMountMode::Auto);
    let policy: XrayCachePolicy = XrayCachePolicy::configs()
      .with(XrayAssetType::Ogf)
      // Creatures share a few animation files, so each is parsed once for all their visuals.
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

  /// Returns a search over the tree's current files.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub fn search(&self) -> XrfResult<XraySearch> {
    self.host.search(&self.roots)
  }

  /// Returns the config dialect: DLTX for the extended engine, else standard.
  pub(crate) fn get_dialect(&self) -> Arc<dyn LtxDialect> {
    DltxDialect::select(self.engine.engine == XrayEngine::Extended)
  }

  /// Returns the reason `name` is no spawn name, if any: empty, too long, or holding a path or an extension.
  fn check_spawn_name(name: &str) -> Option<String> {
    let length: usize = name.chars().count();

    if name.trim().is_empty() {
      return Some(String::from("name the spawn, as 'all'"));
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

  /// Returns the path of spawn `name` in a tree.
  fn get_spawn_path(name: &str) -> String {
    format!("{}\\{name}.{}", Self::SPAWNS_DIRECTORY, Self::SPAWN_EXTENSION)
  }

  /// Lists the names of the tree's spawns.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub fn list_spawns(&self) -> XrfResult<Vec<String>> {
    Ok(
      self
        .search()?
        .list_children(Self::SPAWNS_DIRECTORY)?
        .files
        .iter()
        .filter_map(|asset| asset.get_logical_path().as_str().rsplit('\\').next()?.rsplit_once('.'))
        .filter(|(_, extension)| *extension == Self::SPAWN_EXTENSION)
        .map(|(name, _)| String::from(name))
        .collect(),
    )
  }

  /// Reads the graph of every one of `levels`, from `definitions\levels\<level>.graph`, and joins them into the
  /// world's.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file that is missing or does not read, or saying why the graphs do not join.
  pub(crate) fn read_world_graph(&self, levels: &LevelDefinitions) -> XrfResult<WorldGraph> {
    let search: XraySearch = self.search()?;

    levels.create_graph(|name| {
      let path: String = format!(
        "{}\\{name}.{}",
        Self::LEVEL_DEFINITIONS_DIRECTORY,
        LevelGraph::FILE_EXTENSION
      );

      LevelGraph::decode(&search.read(&path)?)
        .map_err(|error| XrfError::invalid(format!("the level graph {path} does not read: {error}")))
    })
  }

  /// Reads the bytes of `spawns\<name>.spawn`.
  ///
  /// # Errors
  ///
  /// Returns an error when `name` is no spawn name or the file is missing.
  pub fn read_spawn_file(&self, name: &str) -> XrfResult<Vec<u8>> {
    if let Some(reason) = Self::check_spawn_name(name) {
      return Err(XrfError::invalid(reason));
    }

    self.search()?.read(&Self::get_spawn_path(name))
  }

  /// Opens the configs in the tree's dialect and resolves `system.ltx`.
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

  /// Reads every definition file under `definitions` at any depth, but for those read with their level and those of the
  /// sounds and the models, as one layer; empty for a tree with none.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched or a file cannot be read.
  pub(crate) fn read_definitions(&self) -> XrfResult<DefinitionLayer> {
    self.read_definition_files(Self::DEFINITIONS_DIRECTORY, &|directory| {
      let is_of_level: bool = directory
        .rsplit_once('\\')
        .is_some_and(|(parent, _)| parent == Self::LEVEL_DEFINITIONS_DIRECTORY);

      !is_of_level && ![SoundDefinitions::DIRECTORY, ModelSchemas::DIRECTORY].contains(&directory)
    })
  }

  /// Reads the definition files of the sounds, at any depth, as one layer; empty for a tree with none.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched or a file cannot be read.
  pub(crate) fn read_sound_definitions(&self) -> XrfResult<DefinitionLayer> {
    SoundDefinitions::read_layer(&self.search()?)
  }

  /// Reads the definition files of the models, at any depth, as one layer; empty for a tree with none. A file that
  /// cannot be read is added to `issues`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub(crate) fn read_model_definitions(&self, issues: &mut DefinitionIssues) -> XrfResult<DefinitionLayer> {
    ModelDefinitions::read_layer(&self.search()?, issues)
  }

  /// Reads the definition files of the level called `name`, those under `definitions\levels\<name>` at any depth, as
  /// one layer; empty for a level with none.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched or a file cannot be read.
  pub(crate) fn read_level_definitions(&self, name: &str) -> XrfResult<DefinitionLayer> {
    self.read_definition_files(&format!("{}\\{name}", Self::LEVEL_DEFINITIONS_DIRECTORY), &|_| true)
  }

  /// Describes each directory of level definitions that none of `levels` has the name of, so nothing reads it.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub(crate) fn list_unread_levels(&self, levels: &LevelDefinitions) -> XrfResult<Vec<String>> {
    let names: Vec<&str> = levels.list_names().collect();

    Ok(
      self
        .search()?
        .list_children(Self::LEVEL_DEFINITIONS_DIRECTORY)?
        .directories
        .iter()
        .filter(|directory| !names.contains(&directory.as_str()))
        .map(|directory| {
          let closest: String = EditDistance::find_closest(directory, names.iter().copied())
            .map(|closest| format!("; did you mean '{closest}'?"))
            .unwrap_or_default();

          format!(
            "{}\\{directory} is left out: no definition declares the level '{directory}'{closest}",
            Self::LEVEL_DEFINITIONS_DIRECTORY
          )
        })
        .collect(),
    )
  }

  /// Reads every definition file in `directory`, and in each directory under it that `is_entered` takes, as one layer.
  fn read_definition_files(&self, directory: &str, is_entered: &dyn Fn(&str) -> bool) -> XrfResult<DefinitionLayer> {
    let search: XraySearch = self.search()?;
    let mut layer: DefinitionLayer = DefinitionLayer::default();
    let mut directories: Vec<String> = vec![String::from(directory)];

    while let Some(directory) = directories.pop() {
      let listing: XrayDirectoryListing = search.list_children(&directory)?;

      directories.extend(
        listing
          .directories
          .iter()
          .map(|name| format!("{directory}\\{name}"))
          .filter(|directory| is_entered(directory)),
      );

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

  /// Reads the bytes of level `name`'s AI map, `levels\<name>\level.ai`; `None` for a level without one.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched, or the map is refused or does not read.
  pub(crate) fn read_ai_map(&self, name: &str) -> XrfResult<Option<Vec<u8>>> {
    Self::create_level_source(name).read_optional_file(&self.search()?, LevelAiFile::FILE_NAME)
  }

  /// Returns the source of level `name`, `levels\<name>`.
  pub(crate) fn create_level_source(name: &str) -> LevelSource {
    LevelSource::Asset {
      logical_path: format!("{}\\{name}", LevelSource::LEVELS_DIRECTORY),
    }
  }

  /// Reads the game material library, `gamemtl.xr`.
  ///
  /// # Errors
  ///
  /// Returns an error when the library is missing or does not parse.
  pub(crate) fn read_materials(&self) -> XrfResult<GameMtlFile> {
    GameMtlFile::read_from_bytes(self.search()?.read(GameMtlFile::FILE_NAME)?)
  }
}
