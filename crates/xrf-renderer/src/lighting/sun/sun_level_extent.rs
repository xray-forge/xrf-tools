use xrf_math::glam::Vec3;

use crate::scene::static_scene::static_depth_range::StaticDepthRange;

/// How far a level stands along the sun's light and up, which bounds where a cascade's casters stand and how long their
/// shadows are.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SunLevelExtent {
  /// How far along the light it stands, nearest and farthest, which its casters and receivers stand within: measured
  /// from the level rather than the camera, a caster's shadow does not come and go as the camera moves along the light.
  pub along: StaticDepthRange,
  /// How far up it stands, its lowest place and its highest.
  pub up: StaticDepthRange,
}

impl SunLevelExtent {
  /// Metres of the longest shadow it casts on itself under light travelling along `light`, normalized: from its highest
  /// place down to its lowest. Without end under a light that does not come from above, and where no sector says how
  /// high it stands.
  pub(crate) fn get_shadow_length(&self, light: Vec3) -> f32 {
    let height: f32 = self.up.farthest - self.up.nearest;

    if light.y < 0.0 && height >= 0.0 {
      height / -light.y
    } else {
      f32::INFINITY
    }
  }
}
