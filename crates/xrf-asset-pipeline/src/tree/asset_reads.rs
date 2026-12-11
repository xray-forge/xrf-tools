use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::tree::asset_reads_below::AssetReadsBelow;
use crate::tree::asset_tree::AssetTree;

/// A tree's files handed to a rule as it asks for each, every one read kept on record: what a unit was built from is
/// then known by construction. A file asked for and not there is no read.
pub(crate) struct AssetReads<'a> {
  tree: &'a AssetTree,
  reads: Mutex<BTreeSet<XrayLogicalPath>>,
}

impl<'a> AssetReads<'a> {
  pub(crate) fn new(tree: &'a AssetTree) -> Self {
    Self {
      tree,
      reads: Mutex::new(BTreeSet::new()),
    }
  }

  /// The file at `path`, recorded where the tree holds it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is there but cannot be read.
  pub(crate) fn read(&self, path: &XrayLogicalPath) -> XrfResult<Option<Vec<u8>>> {
    let bytes: Option<Vec<u8>> = self.tree.read(path)?;

    if bytes.is_some() {
      // Only inserted into, so a holder's panic leaves the record whole.
      self
        .reads
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(path.clone());
    }

    Ok(bytes)
  }

  /// The tree's files below `directory`, as a reader looking them up by their path there takes them.
  pub(crate) fn below<'r>(&'r self, directory: &'static str) -> AssetReadsBelow<'r, 'a> {
    AssetReadsBelow::new(self, directory)
  }

  /// The tree's root.
  pub(crate) fn get_root(&self) -> &Path {
    self.tree.get_root()
  }

  /// Every file read, by its path in the tree.
  pub(crate) fn into_reads(self) -> BTreeSet<XrayLogicalPath> {
    self.reads.into_inner().unwrap_or_else(PoisonError::into_inner)
  }
}
