use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{HostDestination, HostLinkPolicy, HostRelativePath, StagedBatch, format_path};
use xrf_vfs::XrayLogicalPath;

use crate::tree::asset_tree::AssetTree;
use crate::tree::asset_write::AssetWrite;

/// Writes files into a tree. Each file is staged beside its place, and [`Self::publish`] moves all of them there, so a
/// run that fails or is cancelled leaves the tree as it was.
pub(crate) struct AssetTreeWriter<'a> {
  tree: &'a AssetTree,
  destination: HostDestination,
  batch: StagedBatch,
}

impl<'a> AssetTreeWriter<'a> {
  /// Creates a writer into `tree`, and its directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be created.
  pub(crate) fn new(tree: &'a AssetTree) -> XrfResult<Self> {
    let destination: HostDestination = HostDestination::new(tree.get_root(), HostLinkPolicy::Follow);

    destination.create_root()?;

    Ok(Self {
      tree,
      destination,
      batch: StagedBatch::default(),
    })
  }

  /// Stages `bytes` as the file at `path`, unless the file already has them. An existing file keeps its spelling, and a
  /// new one gets the engine's. The path may be one the listing leaves out, such as the build's store.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or staged.
  pub(crate) fn write(&self, path: &XrayLogicalPath, bytes: &[u8]) -> XrfResult<AssetWrite> {
    let held: PathBuf = self.resolve(path)?;

    if Self::read_file(&held)?.is_some_and(|current| current == bytes) {
      return Ok(AssetWrite::Unchanged);
    }

    let file: PathBuf = match self.tree.find(path) {
      Some(file) => file.to_path_buf(),
      None => self
        .destination
        .prepare_file(&HostRelativePath::new_file(path.as_str(), "Asset")?)?,
    };

    self.batch.stage(&file, bytes)?;

    Ok(AssetWrite::Written)
  }

  /// Reads the file at `path` as it will be once published: the staged bytes, or the existing ones.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read.
  pub(crate) fn read(&self, path: &XrayLogicalPath) -> XrfResult<Option<Vec<u8>>> {
    let file: PathBuf = self.resolve(path)?;

    match self.batch.read(&file)? {
      Some(bytes) => Ok(Some(bytes)),
      None => Self::read_file(&file),
    }
  }

  /// Returns the host path of the file at `path`, existing or new.
  fn resolve(&self, path: &XrayLogicalPath) -> XrfResult<PathBuf> {
    match self.tree.find(path) {
      Some(file) => Ok(file.to_path_buf()),
      None => self
        .destination
        .resolve_file(&HostRelativePath::new_file(path.as_str(), "Asset")?),
    }
  }

  /// Reads the file at `file`; `None` when it does not exist.
  fn read_file(file: &Path) -> XrfResult<Option<Vec<u8>>> {
    match xrf_fs::read(file) {
      Ok(bytes) => Ok(Some(bytes)),
      Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
      Err(error) => Err(XrfError::io(
        format!("{} was not read: {error}", format_path(file)),
        error.kind(),
      )),
    }
  }

  /// Moves every staged file into place.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file that could not be replaced. Files before it are already in place.
  pub(crate) fn publish(self) -> XrfResult {
    self.batch.publish()?;

    Ok(())
  }
}
