use crate::lighting::weather::render_clouds::RenderClouds;
use crate::lighting::weather::render_sky_kind::RenderSkyKind;

/// Sky of a scene, which is drawn behind it, reflected by it and lights it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderSky {
  pub kind: RenderSkyKind,
  /// Blend from the first to the second of each pair of textures the sky and its clouds name, from 0 to 1.
  pub blend: f32,
  pub clouds: RenderClouds,
  /// Name of the lens flare around the sun or the moon, among those of the level's weather, or `None`.
  pub sun: Option<String>,
}
