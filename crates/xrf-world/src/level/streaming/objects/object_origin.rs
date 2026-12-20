use std::sync::Arc;

use xrf_renderer_contract::RenderLevelSpawn;
use xrf_streaming::LoaderReceiver;

use crate::host::object::world_object_frame::WorldObjectFrame;
use crate::host::object::world_object_provider::WorldObjectProvider;

/// Source of a scene's objects.
pub(crate) enum ObjectOrigin {
  /// Level spawn not asked for yet: read from the scene's first frame, unless a host provides the objects before it.
  Unread,
  /// Level spawn read once on the workers: the pending answer, `None` once taken.
  Spawn(Option<LoaderReceiver<Option<RenderLevelSpawn>>>),
  /// Host provider, read once per frame.
  Host {
    provider: Arc<dyn WorldObjectProvider>,
    /// Last answered revision; `None` before the first.
    revision: Option<u64>,
    /// This frame's read, kept between frames so reads stop allocating once grown.
    frame: Box<WorldObjectFrame>,
  },
}
