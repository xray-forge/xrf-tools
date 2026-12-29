use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_socket_light::WorldHostSocketLight;

/// Effects and lights of a host at its objects' sockets this frame; empty for a level without a host.
#[derive(Clone, Copy, Default)]
pub(crate) struct HostedSockets<'a> {
  /// Effects started this frame.
  pub effects: &'a [WorldHostEffect],
  /// Lights that exist this frame.
  pub lights: &'a [WorldHostSocketLight],
}
