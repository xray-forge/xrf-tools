use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;

/// Grass benders and shots of a host this frame; empty for a level without a host.
#[derive(Clone, Copy, Default)]
pub(crate) struct HostedGrass<'a> {
  /// Creatures moving through the grass.
  pub benders: &'a [WorldHostGrassBender],
  /// Shots fired this frame.
  pub shots: &'a [WorldHostGrassShot],
}
