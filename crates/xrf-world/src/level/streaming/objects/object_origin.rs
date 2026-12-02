use std::sync::Arc;

use xrf_renderer::{LoaderReceiver, RenderLevelSpawn};

use crate::host::object::world_fed_object::WorldFedObject;
use crate::host::object::world_fed_transform::WorldFedTransform;
use crate::host::object::world_object_feed::WorldObjectFeed;
use crate::level::streaming::objects::lighting::object_estimates::ObjectEstimates;

/// Source of a scene's objects.
pub(crate) enum ObjectOrigin {
  /// Level spawn read once on the workers: the pending answer, `None` once taken.
  Spawn(Option<LoaderReceiver<Option<RenderLevelSpawn>>>),
  /// Host feed, read once per frame.
  Fed {
    feed: Arc<dyn WorldObjectFeed>,
    /// Last answered revision; `None` before the first.
    revision: Option<u64>,
    /// Read buffer kept between reads, so reads stop allocating once grown.
    read: Vec<WorldFedObject>,
    /// Movable transform buffer kept between frames, like `read`.
    transforms: Vec<WorldFedTransform>,
    /// Lighting estimates of its objects.
    estimates: ObjectEstimates,
  },
}
