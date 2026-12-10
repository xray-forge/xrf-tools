use std::sync::Arc;

use xrf_renderer_contract::{LoaderReceiver, RenderLevelSpawn};

use crate::host::object::world_object_frame::WorldObjectFrame;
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
    /// This frame's read, kept between frames so reads stop allocating once grown.
    frame: Box<WorldObjectFrame>,
    /// Lighting estimates of its objects, boxed so the host's state does not dwarf the spawn's.
    estimates: Box<ObjectEstimates>,
  },
}
