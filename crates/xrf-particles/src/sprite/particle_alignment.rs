use xrf_math::glam::Vec3;

/// Direction a particle's sprite is turned to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParticleAlignment {
  /// The camera.
  Camera,
  /// The particle's velocity: the sprite's top points along it, and the sprite turns about it to the camera.
  Velocity {
    /// Whether the sprite of a moving particle faces along the velocity instead.
    is_facing_velocity: bool,
    /// Whether the sprite of a still particle is turned by `rotation` alone, whatever the camera.
    is_still_fixed: bool,
    /// Rotation of a still particle's sprite, in radians about each axis.
    rotation: Vec3,
  },
}
