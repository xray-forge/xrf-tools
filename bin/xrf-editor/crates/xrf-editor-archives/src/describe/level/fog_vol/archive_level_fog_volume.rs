use serde::Serialize;
use xray_level::LevelFogVolume;
use xrf_vfs::XrayAssetType;

use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;

/// One volumetric fog volume of a level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelFogVolume {
  /// Config with the simulation settings, an LTX under `$game_config$`; absent when the volume names none.
  pub profile: Option<ArchiveReference>,
  /// Number of obstacles the simulation flows around.
  pub obstacles: usize,
}

impl ArchiveLevelFogVolume {
  /// Describes every fog volume of a level and resolves its profile.
  pub fn of_all(source: &ArchiveDescribeSource<'_>, volumes: &[LevelFogVolume]) -> Vec<Self> {
    volumes.iter().map(|volume| Self::of(source, volume)).collect()
  }

  /// Describes one fog volume.
  fn of(source: &ArchiveDescribeSource<'_>, volume: &LevelFogVolume) -> Self {
    Self {
      profile: (!volume.profile.is_empty())
        .then(|| ArchiveReference::resolve(source, XrayAssetType::Ltx, &volume.profile)),
      obstacles: volume.obstacles.len(),
    }
  }
}
