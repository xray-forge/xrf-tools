use xrf_math::glam::Vec3;

use crate::visual::game_fading_light::GameFadingLight;

/// Light of an explosion that went off, while it fades.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameExplosionLight {
  /// Key of the light among those of the explosions.
  pub(crate) key: u64,
  /// Place in renderer space.
  pub(crate) position: Vec3,
  pub(crate) light: GameFadingLight,
}
