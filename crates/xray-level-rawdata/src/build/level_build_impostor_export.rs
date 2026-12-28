use xray_level::BuildPrjLod;

use crate::build::level_build_impostor_atlas::LevelBuildImpostorAtlas;

/// Impostors of a build's multi-use models.
#[derive(Default)]
pub(crate) struct LevelBuildImpostorExport {
  /// `b_lod` records of the project, with coordinates into the atlas.
  pub(crate) lods: Vec<BuildPrjLod>,
  /// Encoded atlas of the strips, `None` where no model has an impostor.
  pub(crate) atlas: Option<LevelBuildImpostorAtlas>,
}
