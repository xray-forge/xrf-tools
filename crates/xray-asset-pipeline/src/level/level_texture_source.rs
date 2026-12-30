use xray_level_compiler::LevelCompileRequest;
use xrf_error::XrfResult;
use xrf_fs::{FileSource, HostRelativePath};
use xrf_vfs::XrayLogicalPath;

use crate::level::level_paths::LevelPaths;
use crate::tree::{AssetReads, AssetReadsBelow};

/// Texture lookup of a level's build and compile: the level's own textures first, then the tree's, as the game searches
/// `$level$` before `textures`. An own texture is one that no other level reads, such as a terrain image that a
/// gamedata ships only as the level's map.
pub(crate) struct LevelTextureSource<'r, 'a> {
  own: AssetReadsBelow<'r, 'a>,
  shared: AssetReadsBelow<'r, 'a>,
}

impl<'r, 'a> LevelTextureSource<'r, 'a> {
  pub(crate) fn new(reads: &'r AssetReads<'a>, level: &XrayLogicalPath) -> Self {
    Self {
      own: reads.below(LevelPaths::get_own_textures(level)),
      shared: reads.below(LevelCompileRequest::TEXTURES_DIRECTORY),
    }
  }
}

impl FileSource for LevelTextureSource<'_, '_> {
  fn read(&self, path: &HostRelativePath) -> XrfResult<Option<Vec<u8>>> {
    match self.own.read(path)? {
      Some(bytes) => Ok(Some(bytes)),
      None => self.shared.read(path),
    }
  }

  fn describe(&self) -> String {
    format!("{} or {}", self.own.describe(), self.shared.describe())
  }
}
