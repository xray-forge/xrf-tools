use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLight, RenderLightSpot, RenderLightVolumetrics};

/// Creates a white point light at the origin, unshadowed and without shafts.
pub fn create_point_light(range: f32) -> RenderLight {
  RenderLight {
    position: Vec3::ZERO,
    color: Vec3::ONE,
    range,
    max_range: range,
    source_radius: 0.05,
    spot: None,
    shadow_near_plane: 0.0,
    is_shadowed: false,
    is_baked: false,
    volumetrics: RenderLightVolumetrics::default(),
  }
}

/// Creates a white spot at the origin, lighting `cone` radians across along negative `z`.
pub fn create_spot_light(range: f32, cone: f32) -> RenderLight {
  RenderLight {
    spot: Some(RenderLightSpot {
      direction: Vec3::NEG_Z,
      right: Vec3::X,
      outer_angle: cone / 2.0,
      projector: None,
    }),
    ..create_point_light(range)
  }
}
