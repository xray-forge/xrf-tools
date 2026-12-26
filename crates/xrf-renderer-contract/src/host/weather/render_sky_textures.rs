use crate::host::weather::weather_texture_kind::WeatherTextureKind;
use crate::lighting::weather::render_sky::RenderSky;

/// Requests for the textures of a weather's skies; a sky is not drawn before its textures are resident.
pub trait RenderSkyTextures {
  /// Requests every texture a sky samples and returns whether all are resident.
  fn request_sky(&mut self, sky: &RenderSky) -> bool;

  /// Requests a texture ahead of the frame that draws it.
  fn prefetch(&mut self, reference: &str, kind: WeatherTextureKind);
}
