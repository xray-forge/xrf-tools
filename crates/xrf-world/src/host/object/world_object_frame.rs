use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_pose::WorldHostPose;
use crate::host::object::world_host_transform::WorldHostTransform;

/// State of a host's objects at one scene frame, filled in one read ([`crate::WorldObjectProvider::read`]) from a
/// single moment of the host.
///
/// The buffer is kept between frames and emptied before each read, so reads stop allocating once it has grown. Entries
/// name objects by the provider's keys; one with an unknown key or a missing bone is ignored.
#[derive(Debug, Default)]
pub struct WorldObjectFrame {
  /// Every current object, in ascending order of unique keys; filled only when the read returns `Changed`.
  pub objects: Vec<WorldHostObject>,
  /// Transforms of the movable objects that moved, in any order.
  pub transforms: Vec<WorldHostTransform>,
  /// Cycles played by animated objects ([`crate::WorldObjectModel::is_animated`]), listed every frame for every
  /// partition.
  ///
  /// Repeating a playing cycle only changes its rate; a new one blends in over the cycle on its partitions.
  pub cycles: Vec<WorldHostCycle>,
  /// Bone transforms set by the host, listed every frame they apply. The object's cycles advance unseen meanwhile and
  /// are drawn again from the first frame without an entry.
  pub poses: Vec<WorldHostPose>,
  /// Effects started since the last read, each played once.
  pub effects: Vec<WorldHostEffect>,
  /// Lights that exist this frame; one that is not listed is removed.
  pub lights: Vec<WorldHostLight>,
  /// Creatures bending the grass this frame; one that is not listed stops bending it.
  pub grass_benders: Vec<WorldHostGrassBender>,
  /// Shots fired since the last read, each pushing the grass once.
  pub grass_shots: Vec<WorldHostGrassShot>,
}

impl WorldObjectFrame {
  /// Empties every list and keeps the capacity.
  pub fn clear(&mut self) {
    let Self {
      objects,
      transforms,
      cycles,
      poses,
      effects,
      lights,
      grass_benders,
      grass_shots,
    } = self;

    objects.clear();
    transforms.clear();
    cycles.clear();
    poses.clear();
    effects.clear();
    lights.clear();
    grass_benders.clear();
    grass_shots.clear();
  }
}
