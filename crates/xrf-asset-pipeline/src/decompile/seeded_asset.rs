use crate::record::RawdataFile;
use crate::rule::AssetRefusal;
use crate::tree::AssetWrite;

/// What a decompile made of one file.
pub(crate) enum SeededAsset {
  Seeded {
    file: RawdataFile,
    write: AssetWrite,
  },
  /// Edited or deleted since it was seeded, and left so.
  Edited,
  Refused(AssetRefusal),
}
