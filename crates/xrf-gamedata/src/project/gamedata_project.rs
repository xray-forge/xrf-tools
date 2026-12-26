use std::io;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use xrf_chunk::{ChunkReader, InMemoryChunkDataSource};
use xrf_dialog::DialogPartners;
use xrf_engine_target::{XrayEngineDetector, XrayEngineResolution};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_gamemtl::GameMtlFile;
use xrf_job::JobHandle;
use xrf_job::parallel::prelude::*;
use xrf_ltx::{Ltx, SYSTEM_LTX_LOGICAL_PATH};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_vfs::{
  XrayAsset, XrayAssetType, XrayCachePolicy, XrayCacheStats, XrayLogicalPath, XrayMountMode, XrayOutsideEntries,
  XrayPathCollision, XrayReadTraceSummary, XrayRoots, XraySearch, XraySearchPlan, XraySkippedMount, XrayVfs,
};

use crate::project::gamedata_config_visit::GamedataConfigVisit;
use crate::project::gamedata_project_read_options::GamedataProjectReadOptions;

/// Name of the project's search step in a report.
const SEARCH_STEP: &str = "gamedata";

#[derive(Debug)]
pub struct GamedataProject {
  /// Config tree, read through the same snapshot as the checks.
  pub(crate) ltx_project: LtxProject,
  /// Search that every check reads through: the whole tree without the ignored prefixes.
  pub(crate) search: XraySearch,
  /// Location shown in output; the game directory for an installation.
  pub(crate) root: PathBuf,
  /// Engine the tree targets, and the evidence for it.
  pub(crate) engine: XrayEngineResolution,
  /// Dialog partners, read once by `get_dialog_partners`. A plain `OnceLock` suffices instead of a `PoolOnceLock`,
  /// because reading them never fans out over the pool.
  pub(crate) dialog_partners: OnceLock<XrfResult<DialogPartners>>,
}

impl GamedataProject {
  /// Logical directory of the configs.
  pub(crate) const CONFIGS_DIRECTORY: &'static str = "configs";

  /// Logical directory of the merged spawn files, with the game graph and ALife objects.
  pub(crate) const SPAWNS_DIRECTORY: &'static str = "spawns";

  pub fn root(&self) -> &Path {
    &self.root
  }

  /// Returns the engine the project's configs are read as, and the evidence for it.
  pub fn get_engine(&self) -> &XrayEngineResolution {
    &self.engine
  }

  /// Opens a project at a path, mounted as `mode` says.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a directory, when the mode cannot plan it, or when the project has no
  /// `configs\system.ltx`, ignored prefixes included.
  pub fn open_with_mode(mode: XrayMountMode, options: &GamedataProjectReadOptions) -> XrfResult<Self> {
    if !Self::is_valid_gamedata_directory(&options.root) {
      return Err(
        io::Error::new(
          ErrorKind::NotFound,
          format!(
            "Invalid gamedata root provided: {}, an existing directory is required",
            format_path(&options.root)
          ),
        )
        .into(),
      );
    }

    let plan: XraySearchPlan = XraySearchPlan::new().with_root_mode(SEARCH_STEP, &options.root, mode)?;

    // The project is identified through the unfiltered plan, so a run that ignores configs still opens. When nothing
    // ignored reaches the configs and no reads are traced, the checks' own search is used instead, which avoids a
    // second mount.
    let is_probing_the_search: bool = Self::is_keeping_configs(&options.ignored) && !options.is_tracing_reads;
    let (identity, search): (XraySearch, Option<XraySearch>) = if is_probing_the_search {
      let search: XraySearch = plan
        .clone()
        .ignoring(&options.ignored)?
        .open_in(Self::new_verification_vfs())?;

      (search.clone(), Some(search))
    } else {
      (plan.open()?, None)
    };

    // Without this asset the project is not usable.
    if identity.find(SYSTEM_LTX_LOGICAL_PATH)?.is_none() {
      return Err(
        io::Error::new(
          ErrorKind::NotFound,
          format!(
            "Invalid gamedata provided: {}, nothing resolves '{SYSTEM_LTX_LOGICAL_PATH}'",
            format_path(&options.root)
          ),
        )
        .into(),
      );
    }

    let engine: XrayEngineResolution = options.engine.resolve(|| {
      XrayEngineDetector::detect(&XrayRoots::one(options.root.clone(), mode), |logical_path| {
        identity.read(logical_path).ok()
      })
    });

    let search: XraySearch = match search {
      Some(search) => search,
      None => {
        // Traced after the identity probe, so the trace covers only the checks.
        let vfs: XrayVfs = if options.is_tracing_reads {
          Self::new_verification_vfs().with_read_trace()
        } else {
          Self::new_verification_vfs()
        };

        plan.ignoring(&options.ignored)?.open_in(vfs)?
      }
    };

    let ltx_project: LtxProject = LtxProject::open_at_search_opt(
      // The configs directory, not the game root: callers join config paths onto this project's root.
      options.root.join(Self::CONFIGS_DIRECTORY),
      &search,
      Some(Self::CONFIGS_DIRECTORY),
      LtxProjectOptions {
        dialect: Arc::clone(&options.dialect),
        // Several checks read `system.ltx` and the same config roots.
        is_caching_resolutions: true,
        is_with_schemes_check: true,
        is_strict_check: false,
      },
    )
    .map_err(|error| XrfError::invalid(format!("Failed to open gamedata project ltx configs: {error}")))?;

    Ok(Self {
      dialog_partners: OnceLock::new(),
      engine,
      ltx_project,
      root: options.root.clone(),
      search,
    })
  }

  /// Returns whether no `ignored` prefix lies inside the configs or contains them. An invalid prefix returns false, so
  /// the ignoring plan refuses it.
  fn is_keeping_configs(ignored: &[String]) -> bool {
    let Ok(configs) = XrayLogicalPath::new(Self::CONFIGS_DIRECTORY) else {
      return false;
    };

    ignored.iter().all(|prefix| {
      XrayLogicalPath::new(prefix).is_ok_and(|ignored| {
        !ignored.is_under(Self::CONFIGS_DIRECTORY).unwrap_or(true)
          && !configs.is_under(ignored.as_str()).unwrap_or(true)
      })
    })
  }

  /// Creates the VFS the checks read through. It retains motions, configs, spawn files and parsed scripts, so the
  /// checks share one read of each.
  fn new_verification_vfs() -> XrayVfs {
    XrayVfs::new().with_cache_policy(XrayCachePolicy::verification())
  }

  /// Opens a project, treating the path as an installation only when it declares one.
  pub fn open(options: &GamedataProjectReadOptions) -> XrfResult<Self> {
    Self::open_with_mode(XrayMountMode::Auto, options)
  }

  /// Returns the search that every check reads through.
  pub(crate) fn search(&self) -> &XraySearch {
    &self.search
  }

  /// Returns the cache statistics of the project's reads so far.
  pub fn get_cache_stats(&self) -> XrayCacheStats {
    self.search.get_vfs().get_cache_stats()
  }

  /// Returns a summary of the physical reads, or `None` unless the project was opened with `is_tracing_reads`.
  pub fn get_read_trace_summary(&self, hottest: usize) -> Option<XrayReadTraceSummary> {
    self
      .search
      .get_vfs()
      .get_read_trace()
      .map(|trace| trace.get_summary(hottest))
  }

  /// Reads the bytes of a loose or archived asset.
  ///
  /// # Errors
  ///
  /// Returns an error when no asset has the path, or its source cannot be read.
  pub(crate) fn read_bytes(&self, logical_path: &str) -> XrfResult<Vec<u8>> {
    self.search.read(logical_path)
  }

  /// Reads the first `count` bytes of an asset, or all of a shorter one.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_bytes`].
  pub(crate) fn read_head(&self, logical_path: &str, count: usize) -> XrfResult<Vec<u8>> {
    self.search.read_head(logical_path, count)
  }

  /// Reads and parses a chunked asset, or returns the retained parse. A failure is not retained, so each caller gets
  /// the original error.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when no asset has the path, or the error of reading or parsing it.
  pub(crate) fn read_parsed<T, F>(&self, logical_path: &str, parse: F) -> XrfResult<Arc<T>>
  where
    T: Send + Sync + 'static,
    F: FnOnce(&mut ChunkReader<InMemoryChunkDataSource>) -> XrfResult<T>,
  {
    let asset: XrayAsset = self
      .search
      .find(logical_path)?
      .ok_or_else(|| XrfError::not_found(format!("no asset '{logical_path}' in the project")))?;

    self
      .search
      .read_parsed(&asset, |bytes| parse(&mut ChunkReader::from_vec(bytes)?))
  }

  /// Returns the files that are unreachable because another file in the same mount has their engine identity.
  pub fn collisions(&self) -> Vec<XrayPathCollision> {
    self.search.list_collisions()
  }

  /// Returns the declared sources of the installation that could not be opened.
  pub fn skipped_mounts(&self) -> &[XraySkippedMount] {
    self.search.get_vfs().get_skipped_mounts()
  }

  /// Returns, per volume, the archived files registered outside the gamedata directory, which no check reaches.
  pub fn outside_entries(&self) -> Vec<XrayOutsideEntries> {
    self.search.list_outside_entries()
  }
}

/// Config access shared by the checks.
impl GamedataProject {
  /// Resolves every config except scheme files and passes each to `visit` in parallel. Returns one visit per config in
  /// project order, with its reported path and the visitor's result or the resolution error.
  ///
  /// Configs not reached before cancellation are left out; the caller checks for cancellation itself.
  pub(crate) fn visit_configs<R, F>(&self, job: &JobHandle, visit: F) -> Vec<GamedataConfigVisit<R>>
  where
    R: Send,
    F: Fn(&Ltx, &Path) -> R + Sync,
  {
    self
      .ltx_project
      .ltx_file_entries
      .par_iter()
      .filter(|path| !LtxProject::is_ltx_scheme_path(path))
      .filter_map(|path| {
        if job.is_cancelled() {
          return None;
        }

        // The physical path when there is one, so a reader can open it.
        let reported: PathBuf = self.ltx_project.path_of(path);
        let outcome: XrfResult<R> = self
          .ltx_project
          .read_resolution(path)
          .map(|resolved| visit(&resolved.ltx, &reported));

        Some(GamedataConfigVisit {
          path: reported,
          outcome,
        })
      })
      .collect()
  }
}

/// Asset access through the project's search.
impl GamedataProject {
  /// Finds the asset the engine would load for a logical path.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a valid X-Ray logical path.
  pub(crate) fn find(&self, logical_path: &str) -> XrfResult<Option<XrayAsset>> {
    self.search.find(logical_path)
  }

  /// Returns the size of an asset without reading it.
  pub(crate) fn size(&self, logical_path: &str) -> Option<u64> {
    self.search.read_size(logical_path)
  }

  /// Returns every asset of the project, one per logical path, in path order.
  pub(crate) fn entries(&self) -> Vec<XrayAsset> {
    self.search.list_files()
  }

  /// Returns every asset with an extension of the given type, in any directory.
  pub(crate) fn entries_of_type(&self, asset_type: XrayAssetType) -> Vec<XrayAsset> {
    self.search.list_assets(asset_type)
  }

  /// Returns every asset whose logical path ends with `suffix` at a component boundary.
  ///
  /// # Errors
  ///
  /// Returns an error when `suffix` is not a valid X-Ray logical path fragment.
  pub(crate) fn entries_with_suffix(&self, suffix: &str) -> XrfResult<Vec<XrayAsset>> {
    let mut found: Vec<XrayAsset> = Vec::new();

    for asset in self.search.list_files() {
      if asset.get_logical_path().ends_with(suffix)? {
        found.push(asset);
      }
    }

    Ok(found)
  }

  /// Resolves an engine reference under the directory and extension of its asset type.
  ///
  /// # Errors
  ///
  /// Returns an error when the type has no canonical directory, or the reference is not a valid X-Ray path.
  pub(crate) fn resolve(&self, asset_type: XrayAssetType, reference: &str) -> XrfResult<Option<XrayAsset>> {
    Ok(self.search.resolve(asset_type, reference)?.into_asset())
  }

  /// Resolves every asset of one type that a reference names, which may be a `*` mask.
  ///
  /// # Errors
  ///
  /// Returns an error when the type has no canonical directory, the reference is invalid, or a mask has more than one
  /// `*`.
  pub(crate) fn resolve_all(&self, asset_type: XrayAssetType, reference: &str) -> XrfResult<Vec<XrayAsset>> {
    Ok(self.search.resolve(asset_type, reference)?.into_assets())
  }

  /// Returns the logical paths of the spawn files under `spawns`.
  pub(crate) fn spawn_paths(&self) -> Vec<String> {
    self
      .entries_of_type(XrayAssetType::Spawn)
      .into_iter()
      .filter(|location| {
        location
          .get_logical_path()
          .is_under(Self::SPAWNS_DIRECTORY)
          .unwrap_or(false)
      })
      .map(|location| location.get_logical_path().to_string())
      .collect()
  }

  /// Returns the game material library.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when the project has no library, or the error of reading it.
  pub(crate) fn game_materials(&self) -> XrfResult<Arc<GameMtlFile>> {
    self.read_parsed(GameMtlFile::FILE_NAME, GameMtlFile::read_from_chunk)
  }

  /// Resolves an OGF reference under `meshes`.
  ///
  /// # Errors
  ///
  /// Returns an error when the reference is not a valid X-Ray path.
  pub(crate) fn ogf(&self, reference: &str) -> XrfResult<Option<XrayAsset>> {
    self.resolve(XrayAssetType::Ogf, reference)
  }

  /// Resolves a texture reference, appending `.dds` or replacing its authoring extension.
  ///
  /// # Errors
  ///
  /// Returns an error when the reference is not a valid X-Ray path.
  pub(crate) fn dds_texture(&self, reference: &str) -> XrfResult<Option<XrayAsset>> {
    self.resolve(XrayAssetType::Dds, reference)
  }

  /// Reads a resolved asset.
  ///
  /// # Errors
  ///
  /// Returns an error when no mount holds the asset's container, or its source cannot be read.
  pub(crate) fn read_resolved(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    self.search.read_asset(asset)
  }

  /// Reads and parses a resolved asset, or returns the retained parse. Like [`Self::read_parsed`], it retains no
  /// failure.
  ///
  /// # Errors
  ///
  /// Returns the error of reading or parsing the asset.
  pub(crate) fn read_resolved_parsed<T, F>(&self, asset: &XrayAsset, parse: F) -> XrfResult<Arc<T>>
  where
    T: Send + Sync + 'static,
    F: FnOnce(Vec<u8>) -> XrfResult<T>,
  {
    self.search.read_parsed(asset, parse)
  }

  /// Opens a chunk reader over a resolved asset.
  ///
  /// # Errors
  ///
  /// Returns an error when the asset cannot be read or has no chunk.
  pub(crate) fn read_resolved_chunks(&self, asset: &XrayAsset) -> XrfResult<ChunkReader<InMemoryChunkDataSource>> {
    ChunkReader::from_vec(self.read_resolved(asset)?)
  }
}

impl GamedataProject {
  pub fn is_valid_gamedata_directory<P: AsRef<Path>>(path: P) -> bool {
    path.as_ref().exists() && path.as_ref().is_dir()
  }
}

#[cfg(test)]
mod tests {
  use super::GamedataProject;

  fn keeps(ignored: &[&str]) -> bool {
    GamedataProject::is_keeping_configs(&ignored.iter().map(|it| String::from(*it)).collect::<Vec<String>>())
  }

  #[test]
  fn the_default_ignores_leave_the_configs_in_view() {
    assert!(keeps(&[]));
    assert!(keeps(&[
      ".git",
      ".idea",
      "particles_unpacked",
      "textures_unpacked",
      "README.md"
    ]));
    assert!(
      keeps(&["textures", "configs_backup"]),
      "a name only sharing the prefix is not the configs"
    );
  }

  #[test]
  fn ignoring_the_configs_or_anything_in_them_hides_them() {
    assert!(!keeps(&["configs"]));
    assert!(!keeps(&["Configs"]), "the engine's paths fold case");
    assert!(!keeps(&["textures", "configs\\environment"]));
    assert!(!keeps(&["configs/environment/dynamic_weather_graphs.ltx"]));
  }

  #[test]
  fn a_prefix_that_is_no_path_hides_them_too() {
    assert!(!keeps(&["configs\\..\\textures"]));
  }
}
