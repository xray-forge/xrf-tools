use xrf_math::glam::Vec3;

/// Level face crossed by a ray, from [`crate::PhysicsWorld::cast_level_ray`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelRayHit {
  /// Distance from the ray's origin, in metres.
  pub distance: f32,
  /// Point where the ray crosses the face.
  pub point: Vec3,
  /// Unit normal of the face's front; it points along the ray when the ray crosses the face from behind.
  pub normal: Vec3,
  /// Game material id of the face.
  pub material: u16,
}
