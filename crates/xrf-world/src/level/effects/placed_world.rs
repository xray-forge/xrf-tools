use xrf_math::glam::Vec3;

use crate::contract::world_toggles::WorldToggles;
use crate::level::effects::zone_fast_modes::ZoneFastModes;

/// What placing a level's particles reads of the frame: the wind blowing, in engine space, which zones run slow, and
/// what the toggles let play.
#[derive(Clone, Copy)]
pub(crate) struct PlacedWorld<'a> {
  /// The ambient effects' wind, which carries a campfire's idle particles.
  pub wind: Vec3,
  pub zones: &'a ZoneFastModes,
  pub toggles: &'a WorldToggles,
}
