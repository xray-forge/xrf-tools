use std::path::{Path, PathBuf};

use xrf_archive::ArchiveFileDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_vfs::{XrayAsset, XrayMountMode, XraySearch, XraySearchPlan};

use crate::patch::compare::{ArchivePatchOrigins, ArchivePatchSide};
use crate::patch::config::ArchivePatchScope;
use crate::patch::world::{ArchivePatchChecksum, ArchivePatchEntryPoint, ArchivePatchRole};
use crate::path::is_inside_directory;

/// One mounted side of a comparison, reading archives and loose files.
pub(crate) struct ArchivePatchWorld {
  search: XraySearch,
  root: PathBuf,
  role: ArchivePatchRole,
}

impl ArchivePatchWorld {
  /// Mounts an installation, an archive directory, or a loose tree with [`XrayMountMode::Auto`].
  ///
  /// An installation mounts in `fsgame.ltx` order, where later declarations win.
  ///
  /// # Errors
  ///
  /// Returns an error for a root that cannot be planned or mounted, one that mounts nothing, and a volume registered
  /// outside gamedata.
  pub(crate) fn mount(root: &Path, role: ArchivePatchRole) -> XrfResult<Self> {
    Self::of_plan(&Self::plan(root, role)?, root, role)
  }

  /// Returns the search plan of a root, which a caller can split before mounting anything.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the role when the path cannot be planned.
  pub(crate) fn plan(root: &Path, role: ArchivePatchRole) -> XrfResult<XraySearchPlan> {
    XraySearchPlan::new()
      .with_root_mode(role.to_string(), root, XrayMountMode::Auto)
      .map_err(|error| XrfError::invalid(format!("Cannot read the {role} root '{}': {error}", format_path(root))))
  }

  /// Mounts a search plan, with `root` as its name in errors.
  ///
  /// # Errors
  ///
  /// Returns an error for a plan that cannot be mounted or mounts nothing, and for a volume registered outside
  /// gamedata.
  pub(crate) fn of_plan(plan: &XraySearchPlan, root: &Path, role: ArchivePatchRole) -> XrfResult<Self> {
    let world: Self = Self {
      search: plan.open()?,
      root: root.to_path_buf(),
      role,
    };

    if world.search.is_empty() {
      return Err(XrfError::invalid(format!(
        "Nothing mounted from the {role} root '{}'. A comparison needs two worlds, and an empty one would report \
         every file of the other as a difference.",
        world.describe_root()
      )));
    }

    ArchivePatchEntryPoint::require_gamedata(world.search.get_vfs(), role)?;

    Ok(world)
  }

  /// Returns the entries in scope, sorted by engine name.
  pub(crate) fn list_scoped(&self, scope: &ArchivePatchScope) -> Vec<XrayAsset> {
    let mut entries: Vec<XrayAsset> = self.search.list_files();

    entries.retain(|asset| scope.admits(asset.get_logical_path().as_str()));

    entries
  }

  /// Returns the origin and size of an entry, adding the origin to `origins`, which both sides share.
  pub(crate) fn to_side(&self, asset: &XrayAsset, origins: &mut ArchivePatchOrigins) -> ArchivePatchSide {
    ArchivePatchSide {
      origin: origins.intern(asset.get_container()),
      size: self
        .search
        .read_size(asset.get_logical_path().as_str())
        .unwrap_or_default(),
    }
  }

  /// Returns the CRC32 an archive recorded for the entry, or computes it from the payload when none is recorded.
  ///
  /// # Errors
  ///
  /// Returns the read error of the payload.
  pub(crate) fn read_checksum(&self, name: &str) -> XrfResult<ArchivePatchChecksum> {
    match self.search.read_recorded_crc(name) {
      Some(crc) => Ok(ArchivePatchChecksum::Recorded(crc)),
      None => Ok(ArchivePatchChecksum::Hashed(ArchiveFileDescriptor::crc_of(
        &self.read_bytes(name)?,
      ))),
    }
  }

  /// Reads the payload of an entry.
  ///
  /// # Errors
  ///
  /// Returns the read error of the mounted entry.
  pub(crate) fn read_bytes(&self, name: &str) -> XrfResult<Vec<u8>> {
    self.search.read(name)
  }

  /// Returns the search over this side.
  pub(crate) fn get_search(&self) -> &XraySearch {
    &self.search
  }

  /// Returns whether `path` is the root of this side or lies inside it.
  pub(crate) fn contains(&self, path: &Path) -> bool {
    is_inside_directory(path, &self.root)
  }

  pub(crate) fn get_root(&self) -> &Path {
    &self.root
  }

  pub(crate) const fn get_role(&self) -> ArchivePatchRole {
    self.role
  }

  pub(crate) fn describe_root(&self) -> String {
    format_path(&self.root).to_string()
  }
}
