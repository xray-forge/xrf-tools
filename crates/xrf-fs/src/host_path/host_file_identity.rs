use std::fs;
use std::io::{Error as IoError, ErrorKind};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
#[cfg(windows)]
use std::path::PathBuf;
use std::path::{Component, Path};

use xrf_error::{XrfError, XrfResult};

use crate::host_path::format_path;

/// Which file a host path reaches, apart from how the path spells it: two paths reach one file through other cases on a
/// disk that ignores case, through a link, or through `..`.
///
/// The device and inode on Unix. On Windows the final path the file system resolves the handle to, since the volume and
/// file index are not stable in the standard library.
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
  /// The file `path` reaches, or `None` where nothing is there.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is there and cannot be inspected.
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

  /// Whether `left` and `right` name one file: by identity where both are there, else by their components compared
  /// without case. The disks the tools write to, and the engine reading what they write, ignore case, so a file not
  /// there yet is the one a spelling in other cases would reach once written.
  ///
  /// # Errors
  ///
  /// Returns an error when either file is there and cannot be inspected.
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
