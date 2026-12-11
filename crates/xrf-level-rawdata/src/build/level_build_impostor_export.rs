use xrf_level::BuildPrjLod;

use crate::build::level_build_impostor_atlas::LevelBuildImpostorAtlas;

/// The impostors a build made of its multi-use models.
#[derive(Default)]
pub(crate) struct LevelBuildImpostorExport {
  /// The project's `b_lod`s, their coordinates into the atlas.
  pub(crate) lods: Vec<BuildPrjLod>,
  /// The strips packed and encoded, `None` where there is no impostor.
  pub(crate) atlas: Option<LevelBuildImpostorAtlas>,
}
