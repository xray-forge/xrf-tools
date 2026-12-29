use xray_level::LevelDetailsFile;

use crate::details::level_detail_atlas::LevelDetailAtlas;
use crate::details::level_detail_library::LevelDetailLibrary;

/// Inputs of a level's detail decompile.
#[derive(Clone, Copy)]
pub(crate) struct LevelDetailSources<'a> {
  pub(crate) file: &'a LevelDetailsFile,
  pub(crate) library: &'a LevelDetailLibrary,
  /// Atlas the textures are cut from, if the level has one that reads.
  pub(crate) atlas: Option<&'a LevelDetailAtlas>,
  /// Level name for the objects restored from the level; `None` refuses the models the library lacks.
  pub(crate) restored_name: Option<&'a str>,
}
