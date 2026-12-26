use xrf_math::glam::Vec3;

/// `SMAP_adapt_min`, `SMAP_adapt_optimal` and `SMAP_adapt_max` (`r2_types.h`), in texels.
pub(crate) const LIGHT_SHADOW_MIN_SIZE: u32 = 32;
const OPTIMAL_SIZE: f32 = 768.0;
const MAX_SIZE: f32 = 1536.0;

/// Largest side of a face's tile in texels, which leaves room in the atlas for other lights.
pub(crate) const LIGHT_SHADOW_MAX_TILE: u32 = 1024;

/// Angle by which every face's projection is wider than its cone, in radians: `tan_shift`
/// (`Light_Render_Direct_ComputeXFS.cpp`).
pub(crate) const LIGHT_SHADOW_WIDENING: f32 = 3.5 * std::f32::consts::PI / 180.0;

/// Cone of an omni part, a quarter turn.
pub(crate) const LIGHT_SHADOW_POINT_CONE: f32 = std::f32::consts::FRAC_PI_2;

/// Six faces of a point light along the world's axes, the omni parts of `light::Export`, each as its direction and its
/// up.
pub(crate) const LIGHT_SHADOW_POINT_FACES: [(Vec3, Vec3); 6] = [
  (Vec3::X, Vec3::Y),
  (Vec3::NEG_X, Vec3::Y),
  (Vec3::Y, Vec3::NEG_Z),
  (Vec3::NEG_Y, Vec3::Z),
  (Vec3::Z, Vec3::Y),
  (Vec3::NEG_Z, Vec3::Y),
];

/// Returns the map size of `compute_xf_spot` in texels, larger for a light that is nearer, brighter, longer, wider or
/// facing the camera.
///
/// `distance` runs from the eye to the light's spatial sphere. `duel` tells how far a spot faces the camera, and is one
/// for a point.
pub(crate) fn get_light_shadow_size(range: f32, distance: f32, intensity: f32, duel: f32, cone: f32) -> f32 {
  let area: f32 = (range * range / (1.0 + distance * distance)).clamp(0.0, 1.0);
  let factor: f32 = area.sqrt()
    * intensity.max(0.0).powf(1.0 / 16.0)
    * duel.max(0.0).powf(1.0 / 4.0)
    * (range / 8.0).max(0.0).powf(1.0 / 4.0)
    * (cone / std::f32::consts::FRAC_PI_2).max(0.0).sqrt();

  (factor * OPTIMAL_SIZE)
    .floor()
    .clamp(LIGHT_SHADOW_MIN_SIZE as f32, MAX_SIZE)
}

/// Returns the side of a face's tile: the power of two nearest to its size, within the least and the largest tile.
pub(crate) fn get_light_shadow_tile_size(size: f32) -> u32 {
  let side: u32 = 1 << size.max(1.0).log2().round() as u32;

  side.clamp(LIGHT_SHADOW_MIN_SIZE, LIGHT_SHADOW_MAX_TILE)
}

/// Returns the factor from a view coordinate over its depth to a face's clip space: the cotangent of half the widened
/// cone.
pub(crate) fn get_light_shadow_scale(cone: f32) -> f32 {
  1.0 / f32::midpoint(cone, LIGHT_SHADOW_WIDENING).tan()
}
