use xrf_math::glam::Vec3;

/// A level face a ray crossed, from [`crate::PhysicsWorld::cast_level_ray`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelRayHit {
  /// Distance from the ray's origin, metres.
  pub distance: f32,
  /// Where the ray crossed the face.
  pub point: Vec3,
  /// The face's front normal, unit length; it points along the ray where the ray crossed the face from behind.
  pub normal: Vec3,
  /// The face's game material id.
  pub material: u16,
}
