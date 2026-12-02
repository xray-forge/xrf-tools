use std::sync::Arc;

use xrf_renderer::{LoaderReceiver, RenderLevelSpawn};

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
    /// Lighting estimates of its objects.
    estimates: ObjectEstimates,
  },
}
