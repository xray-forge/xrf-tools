use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_ltx::{
  LTX_SCHEME_EXTENSION, LTX_SCHEME_LTX_FILENAME, Ltx, LtxDialect, LtxDocument, LtxDocumentSource, LtxResolution,
  LtxResolveRequest, LtxSchemeParser, LtxSectionSchemes, LtxStandardDialect, SYSTEM_LTX_FILENAME,
};
use xrf_vfs::{XrayAssetType, XrayCachePolicy, XrayLogicalPath, XrayLookupScope, XrayRoots, XraySearch, XrayVfs};

use crate::project::{LtxProjectOptions, LtxReadCounters, LtxReadCountersSnapshot, LtxResolvedRoot};
use crate::source::{LtxListingCache, LtxVfsSource};

/// LTX project over one VFS scope, naming loose and archived configs alike by logical path.
#[derive(Debug)]
pub struct LtxProject {
  /// Location shown in project output, on the host filesystem.
  pub root: PathBuf,
  /// LTX entry points not included by another config in scope.
  pub ltx_file_entries: Vec<XrayLogicalPath>,
  /// Every LTX logical path in scope.
  pub ltx_files: Vec<XrayLogicalPath>,
  /// Scheme-definition LTX paths in scope.
  pub ltx_scheme_files: Vec<XrayLogicalPath>,
  /// Scheme entry points not included by another config in scope.
  pub ltx_scheme_file_entries: Vec<XrayLogicalPath>,
  /// Section schemes declared by scheme entry points.
  pub ltx_scheme_declarations: LtxSectionSchemes,
  /// Configs that patch another rather than standing alone, as the dialect planned them on opening.
  pub ltx_attachments: Vec<String>,
  /// Search every project file is read through.
  search: XraySearch,
  /// Logical directory that relative config paths start from; `None` for the logical root.
  prefix: Option<XrayLogicalPath>,
  /// Counts of the project's reads and parses.
  counters: Arc<LtxReadCounters>,
  /// Dialect that resolves this project's configs.
  dialect: Arc<dyn LtxDialect>,
  /// Whether resolved roots are kept for the life of the project.
  is_caching_resolutions: bool,
  /// Resolved roots, one cell each, so threads asking for one root at once share a single resolution.
  resolved: Mutex<HashMap<XrayLogicalPath, Arc<LtxResolvedRoot>>>,
  /// Directory listings shared by the project's sources, since DLTX asks for one per root.
  listings: LtxListingCache,
}

impl LtxProject {
  /// Name of the single search step of a project opened over a VFS scope.
  const SEARCH_STEP: &'static str = "configs";

  /// Opens a project over one directory mounted at the logical root.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be indexed or its project files cannot be assembled.
  pub fn open_at_path_opt<P: AsRef<Path>>(root: P, options: LtxProjectOptions) -> XrfResult<Self> {
    let root: &Path = root.as_ref();
    let mut vfs: XrayVfs = XrayVfs::new().with_cache_policy(XrayCachePolicy::configs());

    vfs.mount_directory("", root)?;

    Self::open_at_search_opt(
      root,
      &XraySearch::new(vfs).with_search_path(Self::SEARCH_STEP, XrayLookupScope::all()),
      None,
      options,
    )
  }

  /// Opens a directory-backed project with default options.
  pub fn open_at_path<P: AsRef<Path>>(root: P) -> XrfResult<Self> {
    Self::open_at_path_opt(root, Default::default())
  }

  /// Opens a project over the given roots, narrowed to `prefix`.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, the prefix is not a logical path, or the project cannot be
  /// assembled.
  pub fn open_at_roots_opt(roots: &XrayRoots, prefix: Option<&str>, options: LtxProjectOptions) -> XrfResult<Self> {
    let search: XraySearch = roots
      .to_search_plan()?
      .open_in(XrayVfs::new().with_cache_policy(XrayCachePolicy::configs()))?;

    Self::open_at_search_opt(roots.describe(), &search, prefix, options)
  }

  /// Opens a project over the files `search` reaches, narrowed to `prefix`, keeping the search's record of reads.
  ///
  /// # Errors
  ///
  /// Returns an error when the prefix is not a logical path, a config cannot be read, an include cannot be resolved, or
  /// a scheme declaration is invalid.
  pub fn open_at_search_opt(
    root: impl AsRef<Path>,
    search: &XraySearch,
    prefix: Option<&str>,
    options: LtxProjectOptions,
  ) -> XrfResult<Self> {
    let NarrowedSearch { search, prefix } = Self::narrow_search(search, prefix)?;

    Self::assemble(root.as_ref().to_path_buf(), search, prefix, options)
  }

  /// Opens a project as [`Self::open_at_search_opt`] does, but without listing files, entry points or schemes, for
  /// resolving a known root such as `system.ltx`.
  ///
  /// # Errors
  ///
  /// Returns an error when the prefix is not a logical path.
  pub fn open_lean_at_search_opt(
    root: impl AsRef<Path>,
    search: &XraySearch,
    prefix: Option<&str>,
    options: LtxProjectOptions,
  ) -> XrfResult<Self> {
    let NarrowedSearch { search, prefix } = Self::narrow_search(search, prefix)?;

    Ok(Self {
      dialect: options.dialect,
      is_caching_resolutions: options.is_caching_resolutions,
      prefix,
      search,
      ..Self::empty(root)
    })
  }

  /// Narrows `search` to `prefix`, keeping the snapshot's cache and its retention policy.
  fn narrow_search(search: &XraySearch, prefix: Option<&str>) -> XrfResult<NarrowedSearch> {
    let prefix: Option<&str> = prefix.filter(|prefix| !prefix.is_empty());

    Ok(NarrowedSearch {
      search: search.clone().with_optional_prefix(prefix)?,
      prefix: prefix.map(XrayLogicalPath::new).transpose()?,
    })
  }

  /// Creates an empty project with no mounted files.
  pub fn empty(root: impl AsRef<Path>) -> Self {
    Self {
      counters: LtxReadCounters::new_shared(),
      dialect: Arc::new(LtxStandardDialect),
      is_caching_resolutions: false,
      resolved: Mutex::default(),
      listings: LtxListingCache::default(),
      ltx_file_entries: Vec::new(),
      ltx_files: Vec::new(),
      ltx_attachments: Vec::new(),
      ltx_scheme_declarations: Default::default(),
      ltx_scheme_file_entries: Vec::new(),
      ltx_scheme_files: Vec::new(),
      prefix: None,
      root: root.as_ref().to_path_buf(),
      search: XraySearch::new(XrayVfs::new()),
    }
  }

  /// Collects files, identifies entry points from includes, and parses scheme declarations.
  fn assemble(
    root: PathBuf,
    search: XraySearch,
    prefix: Option<XrayLogicalPath>,
    options: LtxProjectOptions,
  ) -> XrfResult<Self> {
    xrf_profiler::scope!("ltx project open");

    let counters: Arc<LtxReadCounters> = LtxReadCounters::new_shared();
    let listings: LtxListingCache = LtxListingCache::default();
    let source: LtxVfsSource<'_> = LtxVfsSource::new_counted(search.clone(), &counters).with_listings(&listings);

    let ltx_files: Vec<XrayLogicalPath> = Self::collect_logical_paths(&search);

    // Selected by name alone, without reading any file.
    let ltx_scheme_files: Vec<XrayLogicalPath> = if options.is_with_schemes_check {
      ltx_files
        .iter()
        .filter(|path| Self::is_ltx_scheme_path(path))
        .cloned()
        .collect()
    } else {
      Vec::new()
    };

    // In parallel, since parsing every config for its includes takes over 0.5 of opening a project. The document cache
    // loads a config once, even when two threads miss it together.
    let (included, unreadable): (Vec<XrayLogicalPath>, Vec<XrayLogicalPath>) = ltx_files
      .par_iter()
      .map(|path| {
        let directory: &str = Ltx::directory_of(path.as_str());

        match source.read_included(path.as_str()) {
          Ok(includes) => includes
            .iter()
            .map(|include| source.resolve_include(directory, include))
            .collect::<XrfResult<Vec<Vec<String>>>>()
            .and_then(|resolved| {
              resolved
                .iter()
                .flatten()
                .map(|reached| XrayLogicalPath::new(reached))
                .collect::<XrfResult<Vec<XrayLogicalPath>>>()
            })
            .map_err(|_| path),
          // Its include list is unknown, so it becomes an entry point and the verifier reports the reason.
          Err(_) => Err(path),
        }
      })
      .fold(
        || (Vec::new(), Vec::new()),
        |(mut included, mut unreadable), reached| {
          match reached {
            Ok(reached) => included.extend(reached),
            Err(path) => unreadable.push(path.clone()),
          }

          (included, unreadable)
        },
      )
      .reduce(
        || (Vec::new(), Vec::new()),
        |(mut included, mut unreadable), (reached, unread)| {
          included.extend(reached);
          unreadable.extend(unread);

          (included, unreadable)
        },
      );

    // Under DLTX a `mod_system_a.ltx` patches `system.ltx`; verified alone, each of its overrides would look like a
    // patch of an undeclared section.
    let attachments: Vec<String> = options.dialect.plan_attachments(
      &ltx_files
        .iter()
        .map(|path| String::from(path.as_str()))
        .collect::<Vec<String>>(),
      &source,
    )?;

    let mut ltx_file_entries: Vec<XrayLogicalPath> = Vec::new();
    let mut ltx_file_entries_failures: Vec<(XrayLogicalPath, XrayLogicalPath)> = Vec::new();

    // Configs that no other config includes are entry points.
    for ltx_file_path in &ltx_files {
      // An unreadable config is always an entry point, so the verifier reaches it and reports the reason.
      if unreadable.contains(ltx_file_path) {
        ltx_file_entries.push(ltx_file_path.clone());

        continue;
      }

      if included.contains(ltx_file_path) || attachments.iter().any(|it| it == ltx_file_path.as_str()) {
        continue;
      }

      // Finds includes that match only when case is ignored, which works on Windows and fails on Linux. Strict only,
      // since original gamedata has such includes. Both paths are lower case here, so nothing matches.
      if options.is_strict_check
        && let Some(matching_path) = included
          .iter()
          .find(|it| it.as_str().eq_ignore_ascii_case(ltx_file_path.as_str()))
      {
        ltx_file_entries_failures.push((ltx_file_path.clone(), matching_path.clone()));
        continue;
      }

      ltx_file_entries.push(ltx_file_path.clone());
    }

    if !ltx_file_entries_failures.is_empty() {
      return Err(XrfError::invalid(format!(
        "Cannot read LTX project safely, detected case-insensitive #include statements:\n{}",
        ltx_file_entries_failures
          .iter()
          .map(|(first, second)| format!("  - {first} incorrectly imported as {second}"))
          .collect::<Vec<_>>()
          .join("\n")
      )));
    }

    // Scheme files that no other config includes are scheme entry points.
    let ltx_scheme_file_entries: Vec<XrayLogicalPath> = if options.is_with_schemes_check {
      ltx_scheme_files
        .iter()
        .filter_map(|it| if included.contains(it) { None } else { Some(it.clone()) })
        .collect()
    } else {
      Default::default()
    };

    let ltx_scheme_declarations: LtxSectionSchemes = if options.is_with_schemes_check {
      LtxSchemeParser::parse_from_source(
        &LtxVfsSource::new(search.clone()),
        ltx_scheme_file_entries.iter().map(XrayLogicalPath::as_str),
      )?
    } else {
      Default::default()
    };

    Ok(Self {
      counters,
      dialect: Arc::clone(&options.dialect),
      is_caching_resolutions: options.is_caching_resolutions,
      resolved: Mutex::default(),
      listings,
      ltx_attachments: attachments,
      ltx_file_entries,
      ltx_files,
      ltx_scheme_declarations,
      ltx_scheme_file_entries,
      ltx_scheme_files,
      prefix,
      root,
      search,
    })
  }

  /// Returns the LTX logical paths the search reaches, sorted for deterministic assembly.
  fn collect_logical_paths(search: &XraySearch) -> Vec<XrayLogicalPath> {
    let mut paths: Vec<XrayLogicalPath> = search
      .list_assets(XrayAssetType::Ltx)
      .into_iter()
      .map(|asset| asset.get_logical_path().clone())
      .collect();

    paths.sort();

    paths
  }
}

impl LtxProject {
  /// Returns whether the LTX file is a scheme file.
  pub fn is_ltx_scheme_path(path: &XrayLogicalPath) -> bool {
    let name: &str = path.file_name();

    name == LTX_SCHEME_LTX_FILENAME || name.ends_with(LTX_SCHEME_EXTENSION)
  }

  /// Returns the search this project reads its files through.
  pub fn search(&self) -> &XraySearch {
    &self.search
  }

  /// Returns the filesystem path for a loose config, or the logical path for an archived or missing config.
  pub fn path_of(&self, logical_path: &XrayLogicalPath) -> PathBuf {
    self
      .physical_path_of(logical_path)
      .unwrap_or_else(|| PathBuf::from(logical_path.as_str()))
  }

  /// Returns a filesystem path when a loose config resolves.
  pub fn physical_path_of(&self, logical_path: &XrayLogicalPath) -> Option<PathBuf> {
    self
      .search
      .find(logical_path.as_str())
      .ok()
      .flatten()
      .and_then(|asset| asset.to_physical_path())
  }

  /// Resolves one project config under this project's dialect, including includes and inheritance.
  ///
  /// # Errors
  ///
  /// Returns an error if the config is outside the scope or cannot be read or resolved.
  pub fn read_resolution(&self, logical_path: &XrayLogicalPath) -> XrfResult<Arc<LtxResolution>> {
    if !self.is_caching_resolutions {
      // Without caching, the result bypasses the cell and nothing is stored.
      self.counters.record_resolution();

      return Ok(Arc::new(self.resolve(logical_path)?));
    }

    self.resolved_cell(logical_path).get_or_try_init(|| {
      let resolved: Arc<LtxResolution> = Arc::new(self.resolve(logical_path)?);

      // The cell admits one producer per root, so this counts resolutions that ran.
      self.counters.record_resolution();

      Ok(resolved)
    })
  }

  /// Returns the cell of one root's resolution, creating it on first use.
  fn resolved_cell(&self, logical_path: &XrayLogicalPath) -> Arc<LtxResolvedRoot> {
    Arc::clone(
      self
        .resolved
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(logical_path.clone())
        .or_default(),
    )
  }

  /// Reads one config as a parsed document, cached as the VFS snapshot's policy says.
  ///
  /// # Errors
  ///
  /// Returns an error when the config is not in scope, its bytes are not Windows-1251, or it does not parse.
  pub fn read_document(&self, logical_path: &XrayLogicalPath) -> XrfResult<Arc<LtxDocument>> {
    LtxVfsSource::new_counted(self.search.clone(), &self.counters).read_document(logical_path.as_str())
  }

  /// Reads one config's bytes as authored, counting the read.
  ///
  /// # Errors
  ///
  /// Returns an error when the config is not in scope or cannot be read.
  pub(crate) fn read_counted_bytes(&self, logical_path: &XrayLogicalPath) -> XrfResult<Vec<u8>> {
    let bytes: Vec<u8> = self.search.read(logical_path.as_str())?;

    self.counters.record_read(bytes.len() as u64);

    Ok(bytes)
  }

  /// Resolves one root under this project's dialect, without caching the result.
  fn resolve(&self, logical_path: &XrayLogicalPath) -> XrfResult<LtxResolution> {
    xrf_profiler::scope!("ltx resolve", logical_path.as_str());

    let source: LtxVfsSource<'_> = self.source();

    self
      .dialect
      .resolve(logical_path.as_str(), &source, LtxResolveRequest::plain())
  }

  /// Resolves one root with the origin of every field, without caching the result.
  ///
  /// # Errors
  ///
  /// Returns an error if the config is outside the scope or cannot be read or resolved.
  pub fn resolve_explained(&self, logical_path: &XrayLogicalPath) -> XrfResult<LtxResolution> {
    let source: LtxVfsSource<'_> = self.source();

    self.counters.record_resolution();

    self
      .dialect
      .resolve(logical_path.as_str(), &source, LtxResolveRequest::with_provenance())
  }

  /// Drops one root's cached resolution, returning whether there was one.
  pub fn forget_root(&self, logical_path: &XrayLogicalPath) -> bool {
    self
      .resolved
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .remove(logical_path)
      .is_some()
  }

  /// Returns the dialect that resolves this project's configs.
  pub fn get_dialect(&self) -> &Arc<dyn LtxDialect> {
    &self.dialect
  }

  /// Returns the source this project reads documents through, with its cache and read counters.
  pub fn document_source(&self) -> impl LtxDocumentSource + '_ {
    self.source()
  }

  /// Creates a counted source over this project's scope, sharing its directory listings.
  fn source(&self) -> LtxVfsSource<'_> {
    LtxVfsSource::new_counted(self.search.clone(), &self.counters).with_listings(&self.listings)
  }

  /// Resolves a config that `search` reaches under this project's dialect, without caching the result.
  ///
  /// It reads configs outside the project's prefix, such as a level's.
  ///
  /// # Errors
  ///
  /// Returns an error if the config cannot be read or resolved.
  pub fn read_full_in_search(&self, search: &XraySearch, logical_path: &str) -> XrfResult<Ltx> {
    let source: LtxVfsSource<'_> = LtxVfsSource::new_counted(search.clone(), &self.counters);

    self.counters.record_resolution();

    Ok(
      self
        .dialect
        .resolve(logical_path, &source, LtxResolveRequest::plain())?
        .ltx,
    )
  }

  /// Returns the counts of the project's reads and parses so far.
  pub fn get_read_counters(&self) -> LtxReadCountersSnapshot {
    self.counters.get_snapshot()
  }

  /// Prepends the project scope to a relative config path.
  ///
  /// # Errors
  ///
  /// Returns an error if the resulting logical path is invalid.
  pub fn config_path(&self, relative_path: &str) -> XrfResult<XrayLogicalPath> {
    match &self.prefix {
      Some(prefix) => prefix.join(relative_path),
      None => XrayLogicalPath::new(relative_path),
    }
  }

  /// Returns the logical path of `system.ltx` in this project's scope.
  ///
  /// # Errors
  ///
  /// Returns an error if the scoped logical path is invalid.
  pub fn system_ltx_path(&self) -> XrfResult<XrayLogicalPath> {
    self.config_path(SYSTEM_LTX_FILENAME)
  }

  /// Returns the display path for `system.ltx`.
  ///
  /// # Errors
  ///
  /// Returns an error if the scoped logical path is invalid.
  pub fn system_ltx_report_path(&self) -> XrfResult<PathBuf> {
    Ok(self.path_of(&self.system_ltx_path()?))
  }

  /// Reads `system.ltx` with its includes merged and inherited sections resolved.
  ///
  /// # Errors
  ///
  /// Returns an error when the config is not in scope or cannot be read or parsed.
  pub fn system_ltx(&self) -> XrfResult<Arc<LtxResolution>> {
    self.read_resolution(&self.system_ltx_path()?)
  }
}

/// Search narrowed to a project's prefix, with the prefix as a logical path; `None` for the whole search.
struct NarrowedSearch {
  search: XraySearch,
  prefix: Option<XrayLogicalPath>,
}
