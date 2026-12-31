use xrf_math::glam::Vec3;
use xrf_visual::LightSource;

use crate::host::object::world_host_anchor::WorldHostAnchor;

/// Point light of a host this frame, such as a shot's flash (`CShootingObject::Light_Render`) or an explosion's.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostLight {
  /// Key unique among the provider's lights, constant for one light.
  pub key: u64,
  pub anchor: WorldHostAnchor,
  /// What gives the light, which decides the size of its bulb.
  pub source: LightSource,
  /// Colour as the engine passes it to the shaders, and range in metres.
  pub color: Vec3,
  pub range: f32,
  /// Whether it casts shadows. Such a light keeps its range as long as it exists.
  pub is_shadowed: bool,
}
