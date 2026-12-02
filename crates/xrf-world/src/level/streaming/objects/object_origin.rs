use std::sync::Arc;

use xrf_renderer::{LoaderReceiver, RenderLevelSpawn};

use crate::host::object::world_fed_object::WorldFedObject;
use crate::host::object::world_fed_transform::WorldFedTransform;
use crate::host::object::world_object_feed::WorldObjectFeed;
use crate::level::streaming::objects::lighting::object_estimates::ObjectEstimates;

/// Where a scene's objects come from.
pub(crate) enum ObjectOrigin {
  /// The level's own spawn, read once on the workers: its answer on its way, none once taken.
  Spawn(Option<LoaderReceiver<Option<RenderLevelSpawn>>>),
  /// A host's feed, read once a frame.
  Fed {
    feed: Arc<dyn WorldObjectFeed>,
    /// The revision it last answered, none before its first.
    revision: Option<u64>,
    /// What it appends to, kept between reads so a read allocates nothing once grown.
    read: Vec<WorldFedObject>,
    /// What it appends its movable objects' transforms to, kept between frames as `read` is.
    transforms: Vec<WorldFedTransform>,
    /// How the level lights each of its objects where it stands.
    estimates: ObjectEstimates,
  },
}
