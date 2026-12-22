use std::ffi::OsStr;
use std::fs;
use std::fs::{File, Metadata};
use std::io::{ErrorKind, Result as IoResult};
use std::path::{Component, Path, PathBuf};

use xrf_error::{XrfError, XrfResult};

use crate::host_path::{HostLinkPolicy, HostNameFault, HostRelativePath, format_path, resolve_file_link};
use crate::staging::StagedBatch;

/// A destination root that data-named writes only ever grow downwards from.
pub struct HostDestination {
  root: PathBuf,
  link_policy: HostLinkPolicy,
}

impl HostDestination {
  pub fn new(root: &Path, link_policy: HostLinkPolicy) -> Self {
    Self {
      root: root.into(),
      link_policy,
    }
  }

  /// Creates the root itself, once, before anything is written below it.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the root cannot be created.
  pub fn create_root(&self) -> XrfResult {
    fs::create_dir_all(&self.root)?;

    Ok(())
  }

  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Creates the directory `relative` names below the root and returns its host path.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming a component that is not a directory, or a link the policy refuses.
  pub fn create_directory(&self, relative: &HostRelativePath) -> XrfResult<PathBuf> {
    let mut path: PathBuf = self.root.clone();

    for component in relative.as_path().components() {
      path.push(Self::descend(component, relative.as_path())?);

      self.create_component(&path)?;
    }

    Ok(path)
  }

  /// Stages what `write` streams for the file `relative` names below the root, creating the directories above it. A
  /// link in its place is written through, or refused, as the policy says.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when `relative` names no file, or a component on the way down is refused; else as
  /// [`StagedBatch::stage_with`].
  pub fn stage_file(
    &self,
    batch: &StagedBatch,
    relative: &HostRelativePath,
    write: impl FnOnce(&mut File) -> XrfResult,
  ) -> XrfResult {
    let (parent, name) = self.create_parent(relative)?;

    self.stage_file_in(batch, &parent, name, write)
  }

  /// Creates the directories above `relative` and returns its host path, for a writer that opens files by path.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when `relative` names no file, or a component on the way down is refused.
  pub fn prepare_file(&self, relative: &HostRelativePath) -> XrfResult<PathBuf> {
    let (parent, name) = self.create_parent(relative)?;
    let path: PathBuf = parent.join(name);

    self.check_file_slot(&path)?;

    Ok(path)
  }

  /// The host path of the file `relative` names, checked as far as it exists and creating nothing.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when `relative` names no file, or an existing component on the way down is refused.
  pub fn resolve_file(&self, relative: &HostRelativePath) -> XrfResult<PathBuf> {
    if relative.file_name().is_none() {
      return Err(XrfError::invalid(format!(
        "Destination path '{relative}' names no file to write"
      )));
    }

    let mut path: PathBuf = self.root.clone();

    for component in relative.parent().unwrap_or_default().as_path().components() {
      path.push(Self::descend(component, relative.as_path())?);

      match self.read_metadata(&path) {
        Ok(metadata) => self.ensure_directory(&path, &metadata)?,
        // Nothing below a missing directory exists, so there is nothing left to check.
        Err(error) if error.kind() == ErrorKind::NotFound => break,
        Err(error) => return Err(error.into()),
      }
    }

    let path: PathBuf = self.root.join(relative);

    self.check_file_slot(&path)?;

    Ok(path)
  }

  /// Stages `name` as [`Self::stage_file`] does, inside a parent directory this run already walked down to.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when `parent` is not below the root, `name` is not one `HostFileName::new` takes, or a
  /// link the policy refuses already occupies it; else as [`StagedBatch::stage_with`].
  pub fn stage_file_in(
    &self,
    batch: &StagedBatch,
    parent: &Path,
    name: &OsStr,
    write: impl FnOnce(&mut File) -> XrfResult,
  ) -> XrfResult {
    // Lexical and free: a parent reaching the root from anywhere else, or climbing back out of it, is refused rather
    // than trusted.
    let is_below_root: bool = parent.strip_prefix(&self.root).is_ok_and(|below: &Path| {
      below
        .components()
        .all(|component| matches!(component, Component::Normal(_)))
    });

    if !is_below_root {
      return Err(XrfError::invalid(format!(
        "Refusing to write into '{}': it is not below the destination root '{}'",
        format_path(parent),
        format_path(&self.root)
      )));
    }

    let Some(name) = name.to_str() else {
      return Err(XrfError::invalid(format!(
        "Refusing to write '{}': it is not valid Unicode",
        format_path(name)
      )));
    };

    HostNameFault::check(name).map_err(|fault| XrfError::invalid(format!("Refusing to write '{name}': it {fault}")))?;

    let path: PathBuf = parent.join(name);

    self.check_file_slot(&path)?;

    // Refused links are never resolved, so one put there since the check is replaced rather than written through.
    let target: PathBuf = match self.link_policy {
      HostLinkPolicy::Follow => resolve_file_link(&path)?,
      HostLinkPolicy::Refuse => path,
    };

    batch.stage_with(&target, write)
  }

  fn create_parent<'a>(&self, relative: &'a HostRelativePath) -> XrfResult<(PathBuf, &'a OsStr)> {
    let Some(name) = relative.file_name() else {
      return Err(XrfError::invalid(format!(
        "Destination path '{relative}' names no file to write"
      )));
    };

    let parent: HostRelativePath = relative.parent().unwrap_or_default();

    Ok((self.create_directory(&parent)?, name))
  }

  /// The one step down, refused unless it is an ordinary name, whoever built the path.
  fn descend<'a>(component: Component<'a>, relative: &Path) -> XrfResult<&'a Path> {
    match component {
      Component::Normal(name) => Ok(Path::new(name)),
      _ => Err(XrfError::invalid(format!(
        "Destination path '{}' contains a component that would leave its root",
        format_path(relative)
      ))),
    }
  }

  /// Overwriting a file is ordinary; a link in its place is refused only when the policy says so.
  fn check_file_slot(&self, path: &Path) -> XrfResult {
    if self.link_policy == HostLinkPolicy::Follow {
      return Ok(());
    }

    match fs::symlink_metadata(path) {
      Ok(metadata) if is_link(&metadata) => Err(Self::new_link_error(path)),
      Ok(_) => Ok(()),
      Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
      Err(error) => Err(error.into()),
    }
  }

  /// Makes one component a directory, without walking through a link the policy refuses.
  fn create_component(&self, path: &Path) -> XrfResult {
    match self.read_metadata(path) {
      Ok(metadata) => self.ensure_directory(path, &metadata),
      Err(error) if error.kind() == ErrorKind::NotFound => match fs::create_dir(path) {
        Ok(()) => Ok(()),
        // Another worker of the same run got there first; what it left still has to be a directory.
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
          self.ensure_directory(path, &self.read_metadata(path)?)
        }
        Err(error) => Err(error.into()),
      },
      Err(error) => Err(error.into()),
    }
  }

  fn read_metadata(&self, path: &Path) -> IoResult<Metadata> {
    match self.link_policy {
      HostLinkPolicy::Follow => fs::metadata(path),
      HostLinkPolicy::Refuse => fs::symlink_metadata(path),
    }
  }

  fn ensure_directory(&self, path: &Path, metadata: &Metadata) -> XrfResult {
    if self.link_policy == HostLinkPolicy::Refuse && is_link(metadata) {
      return Err(Self::new_link_error(path));
    }

    if metadata.is_dir() {
      Ok(())
    } else {
      Err(XrfError::invalid(format!(
        "Cannot write into '{}' - it already exists and is not a directory",
        format_path(path)
      )))
    }
  }

  fn new_link_error(path: &Path) -> XrfError {
    XrfError::invalid(format!(
      "Cannot write through '{}' - it is a link, and this run refuses links below its destination",
      format_path(path)
    ))
  }
}

/// Whether an existing entry redirects a write somewhere the path does not spell.
///
/// Windows tests the reparse-point attribute: a junction or an unknown filter-driver tag redirects as a symlink does.
#[cfg(windows)]
fn is_link(metadata: &Metadata) -> bool {
  use std::os::windows::fs::MetadataExt;

  const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;

  metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_link(metadata: &Metadata) -> bool {
  metadata.is_symlink()
}
