use xrf_math::glam::Mat4;

/// Place where a sector's mesh stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticSectorPlace {
  pub transform: Mat4,
  /// Scale and offset of the share of the sky that its vertices hold.
  pub sky_visibility_scale: f32,
  pub sky_visibility_offset: f32,
  /// Index in the sector's impostors of the one that stands in for it from afar.
  pub impostor: Option<u32>,
}
