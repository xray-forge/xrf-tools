use xrf_math::glam::Vec3;

use crate::host::object::world_host_socket::WorldHostSocket;

/// An unshadowed point light at a socket this frame, as a shot's flash stands at its weapon's fire point
/// (`CShootingObject::Light_Render`).
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostLight {
  /// Unique among the provider's lights, and kept by one light from frame to frame.
  pub key: u64,
  pub socket: WorldHostSocket,
  /// Its colour as the engine hands it to the shaders, and its range in metres.
  pub color: Vec3,
  pub range: f32,
}
