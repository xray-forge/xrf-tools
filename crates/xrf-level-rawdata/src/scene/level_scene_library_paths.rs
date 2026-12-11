use std::path::PathBuf;

/// Where a library object of a decompiled scene goes below its objects root, and its thumbnail beside it
/// ([`crate::LevelSceneLibraryFile::get_paths`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelSceneLibraryPaths {
  pub object: PathBuf,
  pub thumbnail: PathBuf,
}
