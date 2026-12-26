use xrf_math::glam::Vec3;

use crate::scene::static_scene::static_depth_range::StaticDepthRange;

/// Extent of a level along the sun's light and up, which bounds the casters of a cascade and the length of their
/// shadows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SunLevelExtent {
  /// Nearest and farthest place of the level's sectors along the light. It bounds casters and receivers by the level and
  /// not by the camera, so shadows do not appear or vanish as the camera moves along the light. A movable object past it
  /// towards the sun is out of the maps and casts no shadow.
  pub along: StaticDepthRange,
  /// Lowest and highest place of the level.
  pub up: StaticDepthRange,
}

impl SunLevelExtent {
  /// Returns the length in metres of the longest shadow in the level under light along the normalized `light`, from its
  /// highest place to its lowest.
  ///
  /// It is infinite for light that does not come from above, and for a level without sectors to give its height.
  pub(crate) fn get_shadow_length(&self, light: Vec3) -> f32 {
    let height: f32 = self.up.farthest - self.up.nearest;

    if light.y < 0.0 && height >= 0.0 {
      height / -light.y
    } else {
      f32::INFINITY
    }
  }
}
