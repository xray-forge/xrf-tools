use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_pose::WorldHostPose;
use crate::host::object::world_host_transform::WorldHostTransform;

/// What a host's objects are at one scene frame, filled in one read ([`crate::WorldObjectProvider::read`]) so all of
/// it stands at one moment of the host. Kept between frames and emptied before each read, so reads stop allocating once
/// it has grown. Each list takes keys of objects the provider returned; an unknown key, or a bone its object lacks,
/// plays and stands nowhere.
#[derive(Debug, Default)]
pub struct WorldObjectFrame {
  /// Every object present, keys ascending and unique; filled only when the read answers `Changed`.
  pub objects: Vec<WorldHostObject>,
  /// Movable objects' transforms; only those that moved are needed, in any order.
  pub transforms: Vec<WorldHostTransform>,
  /// The cycles animated objects ([`crate::WorldObjectModel::is_animated`]) play, each one's on every partition it
  /// plays, every frame. A cycle named again while it plays only changes its rate; a new one blends in over the one
  /// playing on its partitions.
  pub cycles: Vec<WorldHostCycle>,
  /// The animated objects whose bones their host stands itself, each one every frame it does; the cycles it plays go on
  /// unseen, and are drawn again from the first frame it is not named.
  pub poses: Vec<WorldHostPose>,
  /// The effects started since the last read, each played once.
  pub effects: Vec<WorldHostEffect>,
  /// The lights standing, each one every frame it stands, gone the first frame it is not named.
  pub lights: Vec<WorldHostLight>,
  /// The creatures bending the grass, each one every frame it moves through the level, gone the first frame it is not
  /// named.
  pub grass_benders: Vec<WorldHostGrassBender>,
  /// The shots fired since the last read, each pushing the grass once.
  pub grass_shots: Vec<WorldHostGrassShot>,
}

impl WorldObjectFrame {
  /// Empties every list, keeping what each has grown to.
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
