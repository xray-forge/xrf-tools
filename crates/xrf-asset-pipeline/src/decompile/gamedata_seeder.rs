use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::decompile::seeded_asset::SeededAsset;
use crate::record::{FileDigest, RawdataFile, RawdataRecord, RecordPath};
use crate::rule::AssetRefusal;
use crate::tree::{AssetTree, AssetTreeWriter, AssetWrite};

/// Puts decompiled files into a tree people may have edited since an earlier decompile wrote it.
pub(crate) struct GamedataSeeder<'a> {
  pub(crate) tree: &'a AssetTree,
  pub(crate) writer: &'a AssetTreeWriter<'a>,
  /// What the earlier decompile wrote.
  pub(crate) previous: &'a RawdataRecord,
  /// The files to write over whatever was made of them.
  pub(crate) forced: &'a [XrayLogicalPath],
}

impl GamedataSeeder<'_> {
  /// Writes `bytes` as the file at `path` where nobody touched it since it was last seeded, or it is forced.
  ///
  /// # Errors
  ///
  /// Returns an error when the file there cannot be read, or the new one staged.
  pub(crate) fn seed(&self, path: &XrayLogicalPath, bytes: &[u8]) -> XrfResult<SeededAsset> {
    let file: RawdataFile = RawdataFile {
      seeded: FileDigest::of(bytes),
    };

    let current: Option<FileDigest> = self.tree.read(path)?.map(|current| FileDigest::of(&current));

    if current == Some(file.seeded) {
      return Ok(SeededAsset::Seeded {
        file,
        write: AssetWrite::Unchanged,
      });
    }

    if !self.forced.contains(path) {
      let previous: Option<FileDigest> = self
        .previous
        .files
        .get(&RecordPath::from(path))
        .map(|previous| previous.seeded);

      if current != previous {
        return Ok(match (previous, current) {
          (Some(previous), _) if previous == file.seeded => SeededAsset::Edited,
          (Some(_), Some(_)) => Self::refuse(
            path,
            "it was edited since it was decompiled, and the gamedata changed too",
          ),
          (Some(_), None) => Self::refuse(
            path,
            "it was deleted since it was decompiled, and the gamedata changed too",
          ),
          (None, _) => Self::refuse(path, "the tree holds another file there, which no decompile wrote"),
        });
      }
    }

    Ok(SeededAsset::Seeded {
      file,
      write: self.writer.write(path, bytes)?,
    })
  }

  fn refuse(path: &XrayLogicalPath, reason: &str) -> SeededAsset {
    SeededAsset::Refused(AssetRefusal::new(path, reason))
  }
}
