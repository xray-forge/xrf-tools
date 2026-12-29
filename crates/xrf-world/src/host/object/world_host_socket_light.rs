use xrf_math::glam::Vec3;

use crate::host::object::world_host_socket::WorldHostSocket;

/// Unshadowed point light at a socket this frame, such as a shot's flash at the fire point
/// (`CShootingObject::Light_Render`).
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostSocketLight {
  /// Key unique among the provider's lights, constant for one light.
  pub key: u64,
  pub socket: WorldHostSocket,
  /// Colour as the engine passes it to the shaders, and range in metres.
  pub color: Vec3,
  pub range: f32,
}
