use std::path::{Path, PathBuf};

use xrf_error::XrfResult;

use crate::mount::{XrayMountId, XrayMountMode, XrayMountPlan, XrayOpenedSources, XrayRootProbe, XraySkippedMount};
use crate::search::plan::PlannedSearchPath;
use crate::search::{XraySearch, XraySearchPath};
use crate::source::XraySourceKind;
use crate::vfs::XrayVfs;

/// An ordered search declared before anything is mounted, so the order survives the mounting.
///
/// The one way a path becomes mounts: [`Self::open`] gives a tool a VFS of its own, and [`Self::mount_into`] adds the
/// search paths to a VFS someone else holds.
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

  /// Searches an asset's own X-Ray root, then the installation containing it.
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

  /// Searches one root, named by the caller because only the caller knows what it means to a reader.
  ///
  /// # Errors
  ///
  /// Returns an error when the root exists but cannot be planned.
  pub fn with_root(self, label: impl Into<String>, root: impl AsRef<Path>) -> XrfResult<Self> {
    self.with_root_mode(label, root, XrayMountMode::Auto)
  }

  /// Searches one root, read the way the caller says rather than through the default.
  ///
  /// # Errors
  ///
  /// Returns an error when the root exists but cannot be planned, such as [`XrayMountMode::Installation`] on a path
  /// declaring none. A root that is not there is an empty search path that reports it as skipped.
  pub fn with_root_mode(
    mut self,
    label: impl Into<String>,
    root: impl AsRef<Path>,
    mode: XrayMountMode,
  ) -> XrfResult<Self> {
    let root: PathBuf = root.as_ref().to_path_buf();

    // A volume named as a root is a root: dropping it for not being a directory would silently search nothing,
    // which reads exactly like an archive whose entries have all gone missing.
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

  /// This plan with every loose directory it mounts omitting the logical prefixes `ignored` names; archive volumes are
  /// unaffected, since nothing writes work in progress into a volume.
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

  /// This plan keeping only the sources of one kind, search path by search path: an installation's volume sets apart
  /// from the loose trees overriding them, decided by one reading of its fsgame file rather than two that could
  /// disagree.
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

  /// Whether nothing has been declared to search.
  pub fn is_empty(&self) -> bool {
    self.search_paths.is_empty()
  }

  /// How many sources the search paths plan to mount, before any is opened: none for a plan whose every search path
  /// searches nothing, as one keeping the volumes of a tree holding only loose files does.
  pub fn count_sources(&self) -> usize {
    self.search_paths.iter().map(|search_path| search_path.plan.len()).sum()
  }

  /// A search over a VFS of its own, mounting every declared search path.
  ///
  /// # Errors
  ///
  /// As [`Self::mount_into`].
  pub fn open(&self) -> XrfResult<XraySearch> {
    self.open_in(XrayVfs::new())
  }

  /// A search over `vfs`, a snapshot built the way the caller needs it (a cache policy, a read trace), with every
  /// declared search path mounted into it.
  ///
  /// # Errors
  ///
  /// As [`Self::mount_into`].
  pub fn open_in(&self, mut vfs: XrayVfs) -> XrfResult<XraySearch> {
    let search_paths: Vec<XraySearchPath> = self.mount_into(&mut vfs)?;

    Ok(XraySearch::new(vfs).with_search_paths(search_paths))
  }

  /// Mounts every declared search path into a VFS and returns the search paths in search order, the sources opened in
  /// parallel on the caller's pool: called under no lock, since the calling thread may take other jobs meanwhile.
  ///
  /// # Errors
  ///
  /// Returns an error when a mount plan cannot be applied to the VFS. A source that fails to open is logged, recorded
  /// on the VFS and reported by its search path as skipped, so a partly readable installation still resolves what it
  /// can.
  pub fn mount_into(&self, vfs: &mut XrayVfs) -> XrfResult<Vec<XraySearchPath>> {
    let opened: XrayOpenedSources = self.open_sources(vfs);

    self.mount_opened(vfs, opened)
  }

  /// Opens every source the plan names that `vfs` has not settled, mounting nothing and changing nothing on disk
  /// ([`XrayOpenedSources::open`]).
  pub(crate) fn open_sources(&self, vfs: &XrayVfs) -> XrayOpenedSources {
    XrayOpenedSources::open(
      self
        .search_paths
        .iter()
        .flat_map(|search_path| vfs.list_unsettled_of(&search_path.plan)),
    )
  }

  /// Mounts every declared search path as [`Self::mount_into`] does, with the sources `opened` holds; one it does not
  /// hold is opened here, on this thread alone.
  ///
  /// # Errors
  ///
  /// As [`Self::mount_into`].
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

  /// Forgets the recorded failures among the sources every search path names, so mounting the plan again tries each of
  /// them.
  pub fn forget_skipped_in(&self, vfs: &mut XrayVfs) {
    for search_path in &self.search_paths {
      vfs.forget_skipped_mounts_of(&search_path.plan);
    }
  }

  /// Whether a source this plan names failed to open in `vfs`, which mounting it again after
  /// [`Self::forget_skipped_in`] would try once more. A root that is not there is not a failure to open.
  pub fn has_failed_in(&self, vfs: &XrayVfs) -> bool {
    self
      .search_paths
      .iter()
      .any(|search_path| !vfs.list_skipped_mounts_of(&search_path.plan).is_empty())
  }

  /// The search paths [`Self::mount_into`] would return, where every source the plan names is settled already; `None`
  /// where one is not.
  ///
  /// A source that failed to open is settled by its recorded failure, which the search path reports as skipped.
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
