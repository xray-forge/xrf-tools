use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;

/// What a host bends the grass with this frame; nothing for a level no host provides.
#[derive(Clone, Copy, Default)]
pub(crate) struct HostedGrass<'a> {
  /// The creatures moving through it.
  pub benders: &'a [WorldHostGrassBender],
  /// The shots fired over it this frame.
  pub shots: &'a [WorldHostGrassShot],
}
