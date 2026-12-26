use xrf_math::glam::Vec3;

use crate::contract::world_toggles::WorldToggles;
use crate::level::effects::zone_fast_modes::ZoneFastModes;

/// Inputs of placing a level's particles in a frame: the wind in engine space, the slowed zones, and the toggles.
#[derive(Clone, Copy)]
pub(crate) struct PlacedWorld<'a> {
  /// Wind of the ambient effects, which carries a campfire's idle particles.
  pub wind: Vec3,
  pub zones: &'a ZoneFastModes,
  pub toggles: &'a WorldToggles,
}
