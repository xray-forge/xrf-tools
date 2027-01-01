use xrf_math::glam::Vec3;

/// Direction a particle's sprite is turned to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RenderParticleAlignment {
  /// The camera.
  Camera,
  /// The particle's velocity: the sprite's top points along it, and the sprite turns about it to the camera.
  Velocity {
    /// Whether the sprite of a moving particle faces along the velocity instead.
    is_facing_velocity: bool,
    /// Direction of the sprite's top while the particle stands still.
    still_top: Vec3,
    /// Direction of the sprite's right while the particle stands still, or `None` where the sprite then turns about its
    /// top to the camera.
    still_right: Option<Vec3>,
  },
}
