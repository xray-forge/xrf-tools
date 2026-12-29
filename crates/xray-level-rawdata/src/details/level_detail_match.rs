use std::path::Path;

use xray_level::DetailModel;

use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;

/// Library detail object that draws one of a level's detail models.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LevelDetailMatch<'a> {
  /// Object's reference under its library root.
  pub(crate) reference: &'a str,
  /// Path of the object's file.
  pub(crate) path: &'a Path,
  /// Model the object exports, with coordinates into its own texture.
  pub(crate) source: &'a DetailModel,
  /// Place of the texture in the level's atlas, `None` where the source's coordinates span nothing on an axis.
  pub(crate) place: Option<LevelBuildAtlasPlace>,
}
