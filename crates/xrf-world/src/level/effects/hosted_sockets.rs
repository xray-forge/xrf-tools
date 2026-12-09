use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_light::WorldHostLight;

/// What a host plays at its objects' sockets this frame; nothing for a level no host provides.
#[derive(Clone, Copy, Default)]
pub(crate) struct HostedSockets<'a> {
  /// The effects started this frame.
  pub effects: &'a [WorldHostEffect],
  /// The lights standing this frame.
  pub lights: &'a [WorldHostLight],
}
