use xrf_vfs::XrayLogicalPath;

use crate::decompile::seeded_file::SeededFile;
use crate::rule::{AssetRefusal, AssetRule};

/// Result of writing one decompiled unit into the tree.
#[derive(Default)]
pub(crate) struct SeededUnit {
  /// Rule of the files; `None` when there are none.
  pub(crate) rule: Option<AssetRule>,
  pub(crate) files: Vec<SeededFile>,
  /// Files edited or deleted since the last decompile and left so.
  pub(crate) edited: Vec<XrayLogicalPath>,
  pub(crate) unconverted: Option<AssetRefusal>,
  /// Reasons nothing of the unit was written; empty when it was.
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
