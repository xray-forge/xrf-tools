use serde::{Deserialize, Serialize};

use crate::build::level_build_atlas::LevelBuildAtlas;
use crate::build::level_build_atlas_sizes::LevelBuildAtlasSizes;

/// Size limit of the impostor atlas, `level_lods.dds` and `level_lods_nm.dds`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelBuildImpostorLimit {
  /// SDK 0.7's limit, 2048 a side or 128 strips of 512 by 64; a level of more is refused.
  Sdk,
  /// 4096 a side or 512 strips, as later editors allow; the largest known levels ship 130 to 153 strips.
  #[default]
  Extended,
}

impl LevelBuildImpostorLimit {
  pub(crate) fn get_sizes(self) -> LevelBuildAtlasSizes {
    match self {
      Self::Sdk => LevelBuildAtlas::LOD_SIZES,
      Self::Extended => LevelBuildAtlas::EXTENDED_LOD_SIZES,
    }
  }
}
