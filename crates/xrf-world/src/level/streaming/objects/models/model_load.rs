use xrf_renderer_contract::StaticModel;

use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::spawn::world_model_skeleton::WorldModelSkeleton;

/// Model packed by a loader thread: its visual and pose, with a skeleton when the world poses it.
pub(crate) struct ModelLoad {
  pub model: StaticModel,
  pub name: WorldObjectModel,
  pub skeleton: Option<WorldModelSkeleton>,
}
