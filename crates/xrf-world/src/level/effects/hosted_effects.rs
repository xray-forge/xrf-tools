use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_light::WorldHostLight;

/// Effects and lights of a host this frame; empty for a level without a host.
#[derive(Clone, Copy, Default)]
pub(crate) struct HostedEffects<'a> {
  /// Effects started this frame.
  pub effects: &'a [WorldHostEffect],
  /// Lights that exist this frame.
  pub lights: &'a [WorldHostLight],
}
