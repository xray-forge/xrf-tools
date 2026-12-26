use std::fs;
use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::path::{Path, PathBuf};

use crate::host_path::format_path;

/// Links followed before a chain is refused as a loop.
const MOST_LINKS: usize = 40;

/// Follows the links at `path` to the file a write there reaches, whether or not that file exists. Returns `path`
/// itself when it is not a link.
///
/// Stage a write for this path to write through a link, because publishing renames over its target and would replace
/// the link.
///
/// # Errors
///
/// Returns an IO error when `path` or a link on the way cannot be read, or the links form a loop.
pub fn resolve_file_link(path: &Path) -> IoResult<PathBuf> {
  let mut resolved: PathBuf = path.to_path_buf();

  for _ in 0..MOST_LINKS {
    match fs::symlink_metadata(&resolved) {
      Ok(metadata) if metadata.is_symlink() => {
        let linked: PathBuf = fs::read_link(&resolved)?;

        // A relative link starts from the directory holding it; an absolute one replaces the whole path.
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
