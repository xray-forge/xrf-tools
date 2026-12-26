use serde::{Deserialize, Serialize};

/// Reading of a view's spot meter, averaged over a square of nine by nine texels at its centre.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderMeterReading {
  /// Scene luminance before exposure, in the units the light is drawn in: cd/m² at the physical light level.
  pub luminance: f32,
  /// Exposed luminance in stops relative to middle grey, 0.18; negative is darker.
  pub stops: f32,
  /// Scale that the frame's light was exposed by.
  pub exposure: f32,
  /// Exposure value at ISO 100 that a reflected-light meter would read, or `None` unless the lighting is linear.
  pub ev100: Option<f32>,
  /// Albedo luminance of the surfaces in linear light, or `None` when the spot shows only sky.
  pub albedo: Option<f32>,
  /// Gloss of the surfaces, as stored in the G-buffer.
  pub gloss: Option<f32>,
  /// Luminance of the diffuse light of the sun and the lamps on the surfaces.
  pub diffuse: Option<f32>,
  /// Specular light of the sun and the lamps on the surfaces.
  pub specular: Option<f32>,
  /// Distance from the camera to the surfaces along the view, in metres.
  pub distance: Option<f32>,
}
