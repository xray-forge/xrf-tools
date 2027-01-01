use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::host::object::world_host_launch::WorldHostLaunch;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_object_light::WorldHostObjectLight;
use crate::host::object::world_host_pose::WorldHostPose;
use crate::host::object::world_host_sustained_effect::WorldHostSustainedEffect;
use crate::host::object::world_host_sustained_sound::WorldHostSustainedSound;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_model::WorldObjectModel;

/// State of a host's objects at one scene frame, filled in one read ([`crate::WorldObjectProvider::read`]) from a
/// single moment of the host.
///
/// The buffer is kept between frames and emptied before each read, so reads stop allocating once it has grown. Entries
/// name objects by the provider's keys; one with an unknown key or a missing bone is ignored.
#[derive(Debug, Default)]
pub struct WorldObjectFrame {
  /// Every current object, in ascending order of unique keys; filled only when the read returns `Changed`.
  pub objects: Vec<WorldHostObject>,
  /// Every light that a current object gives, one an object, in any order; filled only when the read returns `Changed`.
  pub object_lights: Vec<WorldHostObjectLight>,
  /// Models to keep loaded with no object using them, such as those of the weapons a player carries, so an object that
  /// takes one is drawn at once. In any order, repeats allowed; filled only when the read returns `Changed`.
  pub resident_models: Vec<WorldObjectModel>,
  /// Transforms of the movable objects that moved, in any order. Their lights follow them.
  pub transforms: Vec<WorldHostTransform>,
  /// Movable objects drawn this frame as leaving a socket. Each has its transform among `transforms`.
  pub launches: Vec<WorldHostLaunch>,
  /// Cycles played by animated objects ([`crate::WorldObjectModel::is_animated`]), listed every frame for every
  /// partition.
  ///
  /// Repeating a playing cycle only changes its rate; a new one blends in over the cycle on its partitions.
  pub cycles: Vec<WorldHostCycle>,
  /// Bone transforms set by the host, listed every frame they apply. The object's cycles advance unseen meanwhile and
  /// are drawn again from the first frame without an entry.
  pub poses: Vec<WorldHostPose>,
  /// Whether the effects of earlier reads end at once, with their particles and before those of this read start, as when
  /// the host loads another state.
  pub is_effects_restart: bool,
  /// Effects started since the last read, each played once.
  pub effects: Vec<WorldHostEffect>,
  /// Effects that last while listed; one that is not listed dies out.
  pub sustained_effects: Vec<WorldHostSustainedEffect>,
  /// Looped sounds that last while listed; one that is not listed fades out.
  pub sustained_sounds: Vec<WorldHostSustainedSound>,
  /// Lights beside those of the objects that exist this frame; one that is not listed is removed.
  pub lights: Vec<WorldHostLight>,
  /// Creatures bending the grass this frame; one that is not listed stops bending it.
  pub grass_benders: Vec<WorldHostGrassBender>,
  /// Shots fired since the last read, each pushing the grass once.
  pub grass_shots: Vec<WorldHostGrassShot>,
}

impl WorldObjectFrame {
  /// Empties every list, keeping its capacity, and resets the rest.
  pub fn clear(&mut self) {
    let Self {
      objects,
      object_lights,
      resident_models,
      transforms,
      launches,
      cycles,
      poses,
      is_effects_restart,
      effects,
      sustained_effects,
      sustained_sounds,
      lights,
      grass_benders,
      grass_shots,
    } = self;

    objects.clear();
    object_lights.clear();
    resident_models.clear();
    transforms.clear();
    launches.clear();
    cycles.clear();
    poses.clear();
    *is_effects_restart = false;
    effects.clear();
    sustained_effects.clear();
    sustained_sounds.clear();
    lights.clear();
    grass_benders.clear();
    grass_shots.clear();
  }
}
