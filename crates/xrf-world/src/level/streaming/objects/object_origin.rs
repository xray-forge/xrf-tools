use std::sync::Arc;

use xrf_renderer::{LoaderReceiver, RenderLevelSpawn};

use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::level::streaming::objects::lighting::object_estimates::ObjectEstimates;

/// Source of a scene's objects.
pub(crate) enum ObjectOrigin {
  /// Level spawn read once on the workers: the pending answer, `None` once taken.
  Spawn(Option<LoaderReceiver<Option<RenderLevelSpawn>>>),
  /// Host provider, read once per frame.
  Host {
    provider: Arc<dyn WorldObjectProvider>,
    /// Last answered revision; `None` before the first.
    revision: Option<u64>,
    /// Read buffer kept between reads, so reads stop allocating once grown.
    read: Vec<WorldHostObject>,
    /// Movable transform buffer kept between frames, like `read`.
    transforms: Vec<WorldHostTransform>,
    /// Animated objects' cycle buffer kept between frames, like `read`.
    cycles: Vec<WorldHostCycle>,
    /// The effects started and the lights standing this frame, kept between frames like `read`.
    effects: Vec<WorldHostEffect>,
    lights: Vec<WorldHostLight>,
    /// The creatures bending the grass and the shots fired this frame, kept between frames like `read`.
    grass_benders: Vec<WorldHostGrassBender>,
    grass_shots: Vec<WorldHostGrassShot>,
    /// Lighting estimates of its objects, boxed so the host's state does not dwarf the spawn's.
    estimates: Box<ObjectEstimates>,
  },
}
