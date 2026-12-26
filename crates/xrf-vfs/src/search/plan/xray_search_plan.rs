use std::path::{Path, PathBuf};

use xrf_error::XrfResult;

use crate::mount::{XrayMountId, XrayMountMode, XrayMountPlan, XrayOpenedSources, XrayRootProbe, XraySkippedMount};
use crate::search::plan::PlannedSearchPath;
use crate::search::{XraySearch, XraySearchPath};
use crate::source::XraySourceKind;
use crate::vfs::XrayVfs;

/// Ordered search declared before anything is mounted.
///
/// [`Self::open`] mounts it into a new VFS, and [`Self::mount_into`] into an existing one.
#[derive(Clone, Debug, Default)]
pub struct XraySearchPlan {
  search_paths: Vec<PlannedSearchPath>,
}

impl XraySearchPlan {
  /// Label of the search path covering an asset's own X-Ray root.
  pub const ASSET_STEP: &'static str = "asset root";
  /// Label of the search path covering the installation an asset sits in.
  pub const INSTALLATION_STEP: &'static str = "installation";

  pub fn new() -> Self {
    Self::default()
  }

  /// Adds the asset's own X-Ray root, then the installation containing it.
  ///
  /// # Errors
  ///
  /// Returns an error when an installation is found but its fsgame file cannot be read, decoded, or parsed.
  pub fn with_asset(mut self, asset: impl AsRef<Path>) -> XrfResult<Self> {
    let asset: &Path = asset.as_ref();

    self
      .search_paths
      .push(PlannedSearchPath::new(Self::ASSET_STEP, XrayMountPlan::implied(asset)?));
    self.search_paths.push(PlannedSearchPath::new(
      Self::INSTALLATION_STEP,
      XrayMountPlan::implied_install(asset)?,
    ));

    Ok(self)
  }

  /// Adds one root under a label used in reports.
  ///
  /// # Errors
  ///
  /// Returns an error when the root exists but cannot be planned.
  pub fn with_root(self, label: impl Into<String>, root: impl AsRef<Path>) -> XrfResult<Self> {
    self.with_root_mode(label, root, XrayMountMode::Auto)
  }

  /// Adds one root read as `mode`. A missing root becomes an empty search path that reports it as skipped.
  ///
  /// # Errors
  ///
  /// Returns an error when the root exists but cannot be planned, such as [`XrayMountMode::Installation`] on a path
  /// declaring none.
  pub fn with_root_mode(
    mut self,
    label: impl Into<String>,
    root: impl AsRef<Path>,
    mode: XrayMountMode,
  ) -> XrfResult<Self> {
    let root: PathBuf = root.as_ref().to_path_buf();

    // A single volume file is a valid root; reporting it as missing would look like an archive without entries.
    if root.is_dir() || XrayRootProbe::is_volume(&root) {
      self.search_paths.push(PlannedSearchPath::new(label, mode.plan(&root)?));
    } else {
      self.search_paths.push(PlannedSearchPath {
        missing: Some(XraySkippedMount {
          origin: mode.to_string(),
          reason: String::from("neither a directory nor an archive volume is there to mount"),
          path: root,
        }),
        ..PlannedSearchPath::new(label, XrayMountPlan::new())
      });
    }

    Ok(self)
  }

  /// Omits the logical prefixes `ignored` from every loose directory of this plan, replacing an earlier list. Archives
  /// are not affected.
  ///
  /// # Errors
  ///
  /// Returns an error when a prefix is not a valid X-Ray logical path.
  pub fn ignoring(mut self, ignored: &[String]) -> XrfResult<Self> {
    for search_path in &mut self.search_paths {
      search_path.plan = std::mem::take(&mut search_path.plan).ignoring(ignored)?;
    }

    Ok(self)
  }

  /// Returns this plan with only the sources of one kind in each search path, without reading the fsgame file again.
  pub fn of_kind(&self, kind: XraySourceKind) -> Self {
    Self {
      search_paths: self
        .search_paths
        .iter()
        .map(|search_path| PlannedSearchPath {
          plan: search_path.plan.of_kind(kind),
          ..search_path.clone()
        })
        .collect(),
    }
  }

  /// Returns whether the plan declares no search path.
  pub fn is_empty(&self) -> bool {
    self.search_paths.is_empty()
  }

  /// Returns the number of sources planned across all search paths, before any is opened.
  pub fn count_sources(&self) -> usize {
    self.search_paths.iter().map(|search_path| search_path.plan.len()).sum()
  }

  /// Opens a search over a new VFS with every declared search path mounted.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::mount_into`] does.
  pub fn open(&self) -> XrfResult<XraySearch> {
    self.open_in(XrayVfs::new())
  }

  /// Opens a search over `vfs`, prepared with a cache policy or read trace, with every declared search path mounted.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::mount_into`] does.
  pub fn open_in(&self, mut vfs: XrayVfs) -> XrfResult<XraySearch> {
    let search_paths: Vec<XraySearchPath> = self.mount_into(&mut vfs)?;

    Ok(XraySearch::new(vfs).with_search_paths(search_paths))
  }

  /// Mounts every declared search path into a VFS and returns them in search order. Sources open in parallel on the
  /// caller's pool, so call it under no lock: the calling thread may run other jobs meanwhile.
  ///
  /// # Errors
  ///
  /// Returns an error when a mount plan cannot be applied to the VFS. A source that fails to open is not an error: it
  /// is logged, recorded on the VFS and reported by its search path as skipped.
  pub fn mount_into(&self, vfs: &mut XrayVfs) -> XrfResult<Vec<XraySearchPath>> {
    let opened: XrayOpenedSources = self.open_sources(vfs);

    self.mount_opened(vfs, opened)
  }

  /// Opens every planned source that is neither mounted in `vfs` nor recorded there as failed
  /// ([`XrayOpenedSources::open`]). Mounts nothing and changes nothing on disk.
  pub(crate) fn open_sources(&self, vfs: &XrayVfs) -> XrayOpenedSources {
    XrayOpenedSources::open(
      self
        .search_paths
        .iter()
        .flat_map(|search_path| vfs.list_unsettled_of(&search_path.plan)),
    )
  }

  /// Mounts every declared search path as [`Self::mount_into`] does, taking sources from `opened`. A source missing
  /// there is opened here, on this thread.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::mount_into`] does.
  pub(crate) fn mount_opened(
    &self,
    vfs: &mut XrayVfs,
    mut opened: XrayOpenedSources,
  ) -> XrfResult<Vec<XraySearchPath>> {
    let mut search_paths: Vec<XraySearchPath> = Vec::with_capacity(self.search_paths.len());

    for search_path in &self.search_paths {
      let mounts: Vec<XrayMountId> = vfs.mount_plan(&search_path.plan, &mut opened)?;

      search_paths.push(search_path.to_step(vfs, mounts));
    }

    Ok(search_paths)
  }

  /// Forgets the recorded failures of this plan's sources, so mounting it tries them again.
  pub fn forget_skipped_in(&self, vfs: &mut XrayVfs) {
    for search_path in &self.search_paths {
      vfs.forget_skipped_mounts_of(&search_path.plan);
    }
  }

  /// Returns whether a source of this plan is recorded in `vfs` as failed to open. A missing root is not such a
  /// failure.
  pub fn has_failed_in(&self, vfs: &XrayVfs) -> bool {
    self
      .search_paths
      .iter()
      .any(|search_path| !vfs.list_skipped_mounts_of(&search_path.plan).is_empty())
  }

  /// Returns the search paths [`Self::mount_into`] would return, or `None` when a source is neither mounted nor
  /// recorded as failed. Failed sources are reported as skipped.
  pub fn find_mounted(&self, vfs: &XrayVfs) -> Option<Vec<XraySearchPath>> {
    self
      .search_paths
      .iter()
      .map(|search_path| {
        vfs
          .find_mounted_plan(&search_path.plan)
          .map(|mounts| search_path.to_step(vfs, mounts))
      })
      .collect()
  }
}
