use xrf_math::glam::Vec4;

/// Effect that a view may see this frame: a run of particles drawn with one sprite.
///
/// A view draws effects far to near by the middles of their spheres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderParticleEffect {
  /// Index of its sprite in [`RenderSceneParticles::sprites`](crate::RenderSceneParticles::sprites).
  pub sprite: u32,
  /// First of its particles in [`RenderParticles::particles`](crate::RenderParticles::particles), and how many it has.
  pub first: u32,
  pub count: u32,
  /// Sphere around its particles: the middle, then the radius.
  pub sphere: Vec4,
  /// Whether it is seen through the first-person lens instead of the camera's own.
  ///
  /// A view without that lens does not draw it. Its particles stand at their true places either way.
  pub is_first_person: bool,
}
