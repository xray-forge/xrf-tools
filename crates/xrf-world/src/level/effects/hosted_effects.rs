use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_sustained_effect::WorldHostSustainedEffect;

/// Effects and lights of a host this frame; empty for a level without a host.
#[derive(Clone, Copy, Default)]
pub(crate) struct HostedEffects<'a> {
  /// Whether the effects of earlier frames end at once, before those of this one start.
  pub is_restart: bool,
  /// Effects started this frame.
  pub effects: &'a [WorldHostEffect],
  /// Effects that last this frame.
  pub sustained: &'a [WorldHostSustainedEffect],
  /// Lights that exist this frame.
  pub lights: &'a [WorldHostLight],
}
