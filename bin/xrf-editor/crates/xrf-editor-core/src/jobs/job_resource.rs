use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

use crate::tauri_result::TauriResult;

/// Destination a job writes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobResource {
  File(PathBuf),
  Tree(PathBuf),
}

impl JobResource {
  /// Creates a claim on one file, which no other job may write meanwhile.
  pub fn file(path: impl Into<PathBuf>) -> Self {
    Self::File(path.into())
  }

  /// Creates a claim on a directory. No other job may write inside it, or to a directory that contains it, meanwhile.
  pub fn tree(path: impl Into<PathBuf>) -> Self {
    Self::Tree(path.into())
  }

  /// Returns the key `path` is compared by: its existing ancestors resolved and its missing components appended, so a
  /// destination keeps its key once created.
  ///
  /// Jobs still write to the path as authored. Changes to links or mounts during a job are not detected.
  ///
  /// # Errors
  ///
  /// Returns an error when the path cannot be resolved, or on Windows when it is not Unicode.
  pub fn resolve_path(path: &Path) -> TauriResult<PathBuf> {
    let resolved: PathBuf = Self::resolve_host_path(path)
      .map_err(|error| format!("Cannot resolve write destination '{}': {error}", path.display()))?;

    // Windows paths compare without case; Unix paths keep their case and non-Unicode bytes.
    #[cfg(windows)]
    let resolved: PathBuf = PathBuf::from(
      resolved
        .to_str()
        .ok_or_else(|| format!("Cannot compare non-Unicode write destination '{}'", path.display()))?
        .to_lowercase(),
    );

    Ok(resolved)
  }

  /// Returns the claim with its path resolved. Call it before taking the registry lock, as it reads the filesystem.
  pub(super) fn resolve(&self) -> TauriResult<Self> {
    let path: PathBuf = Self::resolve_path(self.path())?;

    Ok(match self {
      Self::File(_) => Self::File(path),
      Self::Tree(_) => Self::Tree(path),
    })
  }

  /// Returns whether two resolved claims overlap: the same file, or a directory that contains the other path.
  pub(super) fn overlaps(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::File(left), Self::File(right)) => left == right,
      (Self::Tree(tree), Self::File(file)) | (Self::File(file), Self::Tree(tree)) => file.starts_with(tree),
      (Self::Tree(left), Self::Tree(right)) => left.starts_with(right) || right.starts_with(left),
    }
  }

  pub(super) fn describe(&self) -> String {
    let kind: &str = match self {
      Self::File(_) => "file",
      Self::Tree(_) => "tree",
    };

    format!("{kind}:{}", self.path().display())
  }

  fn path(&self) -> &Path {
    match self {
      Self::File(path) | Self::Tree(path) => path,
    }
  }

  fn resolve_host_path(path: &Path) -> io::Result<PathBuf> {
    let absolute: PathBuf = std::path::absolute(path)?;
    let mut resolved: PathBuf = PathBuf::new();

    for component in absolute.components() {
      match component {
        Component::CurDir => {}
        Component::ParentDir => {
          resolved.pop();
        }
        Component::Normal(_) => {
          resolved.push(component);
          resolved = Self::resolve_existing_prefix(&resolved)?;
        }
        Component::Prefix(_) => resolved.push(component),
        Component::RootDir => {
          resolved.push(component);
          // Roots are canonicalized too: Windows returns verbatim paths for children, and their roots must match.
          resolved = resolved.canonicalize()?;
        }
      }
    }

    Ok(resolved)
  }

  /// Canonicalizes `path`, or returns it unchanged when it does not exist. A dangling link, an unreadable path or a
  /// file used as a directory is refused.
  fn resolve_existing_prefix(path: &Path) -> io::Result<PathBuf> {
    match path.canonicalize() {
      Ok(canonical) => return Ok(canonical),
      Err(error) if error.kind() == ErrorKind::NotFound => {}
      Err(error) => return Err(error),
    }

    match path.symlink_metadata() {
      Ok(metadata) if metadata.file_type().is_symlink() => {
        return Err(io::Error::new(ErrorKind::NotFound, "destination cannot be resolved"));
      }
      // Created by another job or process after the failed resolution, so it resolves now.
      Ok(_) => return path.canonicalize(),
      Err(error) if error.kind() == ErrorKind::NotFound => {}
      Err(error) => return Err(error),
    }

    if let Some(parent) = path.parent() {
      match parent.metadata() {
        Ok(metadata) if !metadata.is_dir() => {
          return Err(io::Error::new(
            ErrorKind::NotADirectory,
            "an ancestor is not a directory",
          ));
        }
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
        _ => {}
      }
    }

    Ok(path.to_path_buf())
  }
}
