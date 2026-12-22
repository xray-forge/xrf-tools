use std::fs;
use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::path::{Path, PathBuf};

use crate::host_path::format_path;

/// More links than any layout chains, so links leading back to themselves are refused rather than followed for ever.
const MOST_LINKS: usize = 40;

/// The file a write to `path` lands in: where the links at `path` lead, whether or not a file is there yet, or `path`
/// itself where no link is. A staged write takes it for its target, since its rename would otherwise replace the link.
///
/// # Errors
///
/// Returns an IO error when `path` or a link on the way cannot be read, or the links lead back to themselves.
pub fn resolve_file_link(path: &Path) -> IoResult<PathBuf> {
  let mut resolved: PathBuf = path.to_path_buf();

  for _ in 0..MOST_LINKS {
    match fs::symlink_metadata(&resolved) {
      Ok(metadata) if metadata.is_symlink() => {
        let linked: PathBuf = fs::read_link(&resolved)?;

        // A relative link is read from the directory holding it; an absolute one replaces the whole path.
        resolved = resolved.parent().unwrap_or_else(|| Path::new("")).join(linked);
      }
      Ok(_) => return Ok(resolved),
      Err(error) if error.kind() == ErrorKind::NotFound => return Ok(resolved),
      Err(error) => return Err(error),
    }
  }

  Err(IoError::new(
    ErrorKind::InvalidInput,
    format!("Links at '{}' lead to no file", format_path(path)),
  ))
}
