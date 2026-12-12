use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::record::FileDigest;
use crate::tree::asset_reads_below::AssetReadsBelow;
use crate::tree::asset_tree::AssetTree;

/// A tree's files handed to a rule as it asks for each, every one read kept on record with its digest: what a unit was
/// built from is then known by construction, and no file is read again to hash it. A file asked for and not there is no
/// read.
pub(crate) struct AssetReads<'a> {
  tree: &'a AssetTree,
  reads: Mutex<BTreeMap<XrayLogicalPath, FileDigest>>,
}

impl<'a> AssetReads<'a> {
  pub(crate) fn new(tree: &'a AssetTree) -> Self {
    Self {
      tree,
      reads: Mutex::new(BTreeMap::new()),
    }
  }

  /// The file at `path`, recorded where the tree holds it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is there but cannot be read.
  pub(crate) fn read(&self, path: &XrayLogicalPath) -> XrfResult<Option<Vec<u8>>> {
    let bytes: Option<Vec<u8>> = self.tree.read(path)?;

    if let Some(bytes) = &bytes {
      let digest: FileDigest = FileDigest::of(bytes);

      // Only inserted into, so a holder's panic leaves the record whole.
      self
        .reads
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(path.clone(), digest);
    }

    Ok(bytes)
  }

  /// The tree's files below `directory`, as a reader looking them up by their path there takes them.
  pub(crate) fn below<'r>(&'r self, directory: impl Into<String>) -> AssetReadsBelow<'r, 'a> {
    AssetReadsBelow::new(self, directory)
  }

  /// The tree's root.
  pub(crate) fn get_root(&self) -> &Path {
    self.tree.get_root()
  }

  /// Every file read, by its path in the tree, with its digest.
  pub(crate) fn into_reads(self) -> BTreeMap<XrayLogicalPath, FileDigest> {
    self.reads.into_inner().unwrap_or_else(PoisonError::into_inner)
  }
}
