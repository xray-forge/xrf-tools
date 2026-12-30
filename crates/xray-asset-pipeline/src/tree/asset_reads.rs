use std::path::Path;
use std::sync::{Mutex, PoisonError};

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::record::FileDigest;
use crate::tree::asset_reads_below::AssetReadsBelow;
use crate::tree::asset_tree::AssetTree;

/// Reads a tree's files for a rule and records each with its digest, so the record of a unit always has its real inputs
/// and no file is read again for hashing. A missing file is not recorded.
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

  /// Reads and records the file at `path`; `None` when the tree does not have it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file exists but cannot be read.
  pub(crate) fn read(&self, path: &XrayLogicalPath) -> XrfResult<Option<Vec<u8>>> {
    let bytes: Option<Vec<u8>> = self.tree.read(path)?;

    if let Some(bytes) = &bytes {
      let digest: FileDigest = FileDigest::of(bytes);

      // The map is only inserted into, so a panic while it was locked leaves it valid.
      self
        .reads
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(path.clone(), digest);
    }

    Ok(bytes)
  }

  /// Creates a reader of the tree's files below `directory`, by their paths relative to it.
  pub(crate) fn below<'r>(&'r self, directory: impl Into<String>) -> AssetReadsBelow<'r, 'a> {
    AssetReadsBelow::new(self, directory)
  }

  /// Returns the tree's root.
  pub(crate) fn get_root(&self) -> &Path {
    self.tree.get_root()
  }

  /// Returns the digest of every file read, by path in the tree.
  pub(crate) fn into_reads(self) -> BTreeMap<XrayLogicalPath, FileDigest> {
    self.reads.into_inner().unwrap_or_else(PoisonError::into_inner)
  }
}
