use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_fs::{HostDestination, HostLinkPolicy, HostRelativePath, StagedBatch};
use xrf_vfs::XrayLogicalPath;

use crate::tree::asset_tree::AssetTree;
use crate::tree::asset_write::AssetWrite;

/// Writes files into a tree: each staged beside its place, all put there at once by [`Self::publish`], so a run that
/// fails or is cancelled leaves the tree as it was.
pub(crate) struct AssetTreeWriter<'a> {
  tree: &'a AssetTree,
  destination: HostDestination,
  batch: StagedBatch,
}

impl<'a> AssetTreeWriter<'a> {
  /// A writer into `tree`, whose directory it creates.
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

  /// Stages `bytes` as the file at `path`, unless the tree holds them there already. A file the tree holds keeps the
  /// name it is held by; a new one takes the engine's spelling.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or staged.
  pub(crate) fn write(&self, path: &XrayLogicalPath, bytes: &[u8]) -> XrfResult<AssetWrite> {
    if self.tree.read(path)?.is_some_and(|current| current == bytes) {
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

  /// The bytes the tree is to hold at `path` once published: those written, or those it holds already.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read.
  pub(crate) fn read(&self, path: &XrayLogicalPath) -> XrfResult<Option<Vec<u8>>> {
    let file: PathBuf = match self.tree.find(path) {
      Some(file) => file.to_path_buf(),
      None => self
        .destination
        .resolve_file(&HostRelativePath::new_file(path.as_str(), "Asset")?)?,
    };

    match self.batch.read(&file)? {
      Some(bytes) => Ok(Some(bytes)),
      None => self.tree.read(path),
    }
  }

  /// Puts every staged file in place.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file that could not be replaced; those before it are.
  pub(crate) fn publish(self) -> XrfResult {
    self.batch.publish()?;

    Ok(())
  }
}
