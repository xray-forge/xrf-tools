use xrf_math::glam::Vec3;

/// Hit of a particle's path on a surface: the distance along the path and the surface's unit normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleContact {
  pub distance: f32,
  pub normal: Vec3,
}
