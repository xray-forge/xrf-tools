use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process;

use xrf_error::{XrfError, XrfResult};

use crate::host_path::format_path;

/// A new directory below the host's temporary one, which only its holder knows, removed with all it holds once dropped.
#[derive(Debug)]
pub struct TemporaryDirectory {
  path: PathBuf,
}

impl TemporaryDirectory {
  /// Creates a directory named after `label`, the process and the first number not taken.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be created.
  pub fn create(label: &str) -> XrfResult<Self> {
    let root: PathBuf = std::env::temp_dir();

    for number in 0u32.. {
      let path: PathBuf = root.join(format!("{label}-{}-{number}", process::id()));

      match fs::create_dir(&path) {
        Ok(()) => return Ok(Self { path }),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(error) => {
          return Err(XrfError::io(
            format!("{} was not created: {error}", format_path(&path)),
            error.kind(),
          ));
        }
      }
    }

    Err(XrfError::internal(format!("{} has no name left", format_path(&root))))
  }

  pub fn get_path(&self) -> &Path {
    &self.path
  }
}

impl Drop for TemporaryDirectory {
  fn drop(&mut self) {
    // What the host keeps of it is the host's to clear, as with any temporary file.
    let _ = fs::remove_dir_all(&self.path);
  }
}
