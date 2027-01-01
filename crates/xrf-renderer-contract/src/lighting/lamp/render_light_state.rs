use xrf_math::glam::Vec3;

use crate::lighting::lamp::render_light::RenderLight;

/// How a light is drawn in one frame, such as one that flickers or moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderLightState {
  pub position: Vec3,
  pub color: Vec3,
  /// Range of the light, at most its `RenderLight::max_range`.
  pub range: f32,
  /// Visible share of the light, from 0 for one that is out to 1, which scales both its colour and its range.
  pub share: f32,
}

impl RenderLightState {
  /// Returns the state of a light drawn as it is placed.
  pub fn of(light: &RenderLight) -> Self {
    Self {
      position: light.position,
      color: light.color,
      range: light.range,
      share: 1.0,
    }
  }
}
