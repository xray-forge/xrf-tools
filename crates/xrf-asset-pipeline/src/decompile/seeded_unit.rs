use xrf_vfs::XrayLogicalPath;

use crate::decompile::seeded_file::SeededFile;
use crate::rule::{AssetRefusal, AssetRule};

/// What a decompile made of one unit in the tree.
#[derive(Default)]
pub(crate) struct SeededUnit {
  /// The rule the files are told by, where there are any.
  pub(crate) rule: Option<AssetRule>,
  pub(crate) files: Vec<SeededFile>,
  /// The files edited or deleted since they were seeded, and left so.
  pub(crate) edited: Vec<XrayLogicalPath>,
  pub(crate) unconverted: Option<AssetRefusal>,
  /// Why nothing of the unit was written, where nothing was.
  pub(crate) refused: Vec<AssetRefusal>,
}

impl SeededUnit {
  pub(crate) fn refuse(refused: Vec<AssetRefusal>) -> Self {
    Self {
      refused,
      ..Self::default()
    }
  }
}
