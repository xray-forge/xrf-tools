use xrf_math::glam::Vec3;

use crate::host::object::world_host_sustained_sound::WorldHostSustainedSound;

/// Sound that a host lists this frame, at the place of its anchor in engine space.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HostedSound<'a> {
  pub sound: &'a WorldHostSustainedSound,
  pub position: Vec3,
}
