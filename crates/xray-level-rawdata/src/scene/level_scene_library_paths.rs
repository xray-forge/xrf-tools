use std::path::PathBuf;

/// Paths of a library object and its thumbnail below the objects root ([`crate::LevelSceneLibraryFile::get_paths`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelSceneLibraryPaths {
  pub object: PathBuf,
  pub thumbnail: PathBuf,
}
