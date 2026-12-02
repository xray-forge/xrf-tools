use crate::parts::LevelTextureReference;
use crate::weather::LevelWeatherSource;

/// Rain wetting textures as `CBlender_rain` binds them: the splash volume and wall streaks.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelWetSurfaces {
  /// `s_water`, a volume of rippling normals, one slice per moment.
  pub splash: LevelTextureReference,
  /// `s_waterFall`, normals of water running down.
  pub flow: LevelTextureReference,
}

impl LevelWetSurfaces {
  /// Volume `rain_patch_normal` samples by position and time.
  pub(crate) const SPLASH_TEXTURE: &'static str = "water\\water_SBumpVolume";

  /// Normal map of water running down walls.
  pub(crate) const FLOW_TEXTURE: &'static str = "water\\water_flowing_nmap";

  /// Locates both textures through the level's search.
  pub(crate) fn read(source: &LevelWeatherSource<'_>) -> Self {
    Self {
      flow: source.locate(Self::FLOW_TEXTURE),
      splash: source.locate(Self::SPLASH_TEXTURE),
    }
  }
}
