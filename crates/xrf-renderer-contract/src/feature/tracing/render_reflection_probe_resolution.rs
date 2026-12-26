use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Resolution of the reflection probe, a cube of the level around the camera that reflections read when a ray hits
/// nothing on screen.
///
/// A higher one sharpens distant reflections, but takes more memory and more time each frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderReflectionProbeResolution {
  /// 256 texels a side and 12 MB, for soft reflections.
  R256,
  /// 512 texels a side and 50 MB, about a seventh of the frame's detail at the default field of view.
  #[default]
  R512,
  /// 1,024 texels a side and 200 MB, the cost of a planar reflection.
  R1024,
}

impl RenderReflectionProbeResolution {
  /// Every resolution, coarsest first.
  pub const ALL: [Self; 3] = [Self::R256, Self::R512, Self::R1024];

  /// Returns the width of a face, in texels.
  pub const fn get_size(self) -> u32 {
    match self {
      Self::R256 => 256,
      Self::R512 => 512,
      Self::R1024 => 1024,
    }
  }

  /// Returns the mip count of the prefiltered cube, from the faces as drawn down to four texels a side at roughness 1.
  pub const fn get_levels(self) -> u32 {
    match self {
      Self::R256 => 7,
      Self::R512 => 8,
      Self::R1024 => 9,
    }
  }
}
