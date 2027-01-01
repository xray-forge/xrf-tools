use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::weather::sky::sky_parameters::SkyParameters;

/// Bindings for tracing the water's reflected rays that the screen cannot resolve, on a device with ray tracing: the
/// sky for misses, and the level's geometry.
#[derive(Clone, Copy)]
pub(crate) struct TracedWater<'a> {
  pub sky: SkyParameters<'a>,
  pub scene: TracedScene<'a>,
}
