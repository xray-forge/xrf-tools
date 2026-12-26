use std::fs;
use std::io::{Error as IoError, ErrorKind};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
#[cfg(windows)]
use std::path::PathBuf;
use std::path::{Component, Path};

use xrf_error::{XrfError, XrfResult};

use crate::host_path::format_path;

/// Identity of the file a host path reaches, equal for two spellings of one file: through a link, through `..`, or in
/// another case on a disk that ignores case.
///
/// It is the device and inode on Unix, and the resolved final path on Windows, where the standard library has no stable
/// access to the volume and file index.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostFileIdentity {
  #[cfg(unix)]
  device: u64,
  #[cfg(unix)]
  inode: u64,
  #[cfg(windows)]
  resolved: PathBuf,
}

impl HostFileIdentity {
  /// Returns the identity of the file at `path`, or `None` when nothing is there.
  ///
  /// # Errors
  ///
  /// Returns an error when the file exists but cannot be inspected.
  pub fn of(path: &Path) -> XrfResult<Option<Self>> {
    match Self::read(path) {
      Ok(identity) => Ok(Some(identity)),
      Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
      Err(error) => Err(XrfError::io(
        format!("Cannot inspect {}, error: {error}", format_path(path)),
        error.kind(),
      )),
    }
  }

  /// Returns whether `left` and `right` name one file. Two existing files compare by identity; otherwise the path
  /// components compare without case, because the disks the game reads ignore it.
  ///
  /// # Errors
  ///
  /// Returns an error when either file exists but cannot be inspected.
  pub fn is_same_file(left: &Path, right: &Path) -> XrfResult<bool> {
    match (Self::of(left)?, Self::of(right)?) {
      (Some(left), Some(right)) => Ok(left == right),
      _ => Ok(Self::is_same_spelling(left, right)),
    }
  }

  fn is_same_spelling(left: &Path, right: &Path) -> bool {
    let fold = |component: Component<'_>| component.as_os_str().to_string_lossy().to_lowercase();

    left.components().map(fold).eq(right.components().map(fold))
  }

  #[cfg(unix)]
  fn read(path: &Path) -> Result<Self, IoError> {
    let metadata: fs::Metadata = fs::metadata(path)?;

    Ok(Self {
      device: metadata.dev(),
      inode: metadata.ino(),
    })
  }

  #[cfg(windows)]
  fn read(path: &Path) -> Result<Self, IoError> {
    Ok(Self {
      resolved: fs::canonicalize(path)?,
    })
  }
}
