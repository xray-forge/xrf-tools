use std::sync::Arc;

use xrf_streaming::LoaderReceiver;

use crate::host::object::world_object_frame::WorldObjectFrame;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::spawn::world_level_spawn::WorldLevelSpawn;

/// Source of a scene's objects.
pub(crate) enum ObjectOrigin {
  /// Level spawn not requested yet; it is read from the scene's first frame unless a host provides the objects first.
  Unread,
  /// Level spawn read once on the workers; the pending result is `None` once taken.
  Spawn(Option<LoaderReceiver<Option<WorldLevelSpawn>>>),
  /// Host provider, read once per frame.
  Host {
    provider: Arc<dyn WorldObjectProvider>,
    /// Last revision returned; `None` before the first.
    revision: Option<u64>,
    /// Buffer of this frame's read, kept so that reads stop allocating once it has grown.
    frame: Box<WorldObjectFrame>,
  },
}
