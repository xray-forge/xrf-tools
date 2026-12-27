use xrf_error::XrfResult;

use crate::change::XrayChangeKind;
use crate::mount::XrayMountId;
use crate::path::XrayLogicalPath;

/// Change of one logical path in one mount, made by a commit or found on disk.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct XrayChange {
  mount: XrayMountId,
  path: XrayLogicalPath,
  kind: XrayChangeKind,
}

impl XrayChange {
  /// Creates a change for a path whose content was replaced.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a valid X-Ray logical path.
  pub fn modified(mount: XrayMountId, path: &str) -> XrfResult<Self> {
    Self::new(mount, path, XrayChangeKind::Modified)
  }

  /// Creates a change for a path the mount did not hold before.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a valid X-Ray logical path.
  pub fn created(mount: XrayMountId, path: &str) -> XrfResult<Self> {
    Self::new(mount, path, XrayChangeKind::Created)
  }

  /// Creates a change for a path removed from the mount.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a valid X-Ray logical path.
  pub fn deleted(mount: XrayMountId, path: &str) -> XrfResult<Self> {
    Self::new(mount, path, XrayChangeKind::Deleted)
  }

  /// Creates a change of the given kind.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a valid X-Ray logical path.
  pub(crate) fn new(mount: XrayMountId, path: &str, kind: XrayChangeKind) -> XrfResult<Self> {
    Ok(Self {
      mount,
      path: XrayLogicalPath::new(path)?,
      kind,
    })
  }

  pub fn get_mount(&self) -> XrayMountId {
    self.mount
  }

  pub fn get_path(&self) -> &XrayLogicalPath {
    &self.path
  }

  pub fn get_kind(&self) -> XrayChangeKind {
    self.kind
  }

  /// Returns whether the change created or deleted a path, rather than only replacing its bytes.
  pub fn is_structural(&self) -> bool {
    self.kind != XrayChangeKind::Modified
  }
}
