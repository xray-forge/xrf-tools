use xrf_math::glam::Vec3;

use crate::host::sound::world_sound::WorldSound;

/// Sound of an ambient effect starting this frame: the effect's section and its position in engine space.
pub(crate) struct EffectSound<'a> {
  pub effect: &'a str,
  pub sound: &'a WorldSound,
  pub position: Vec3,
}
