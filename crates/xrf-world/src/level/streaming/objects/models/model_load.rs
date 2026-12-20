use xrf_renderer_contract::{RenderModelSkeleton, StaticModel};

use crate::host::object::world_object_model::WorldObjectModel;

/// Model packed by a loader thread: its visual and pose, and the skeleton when the renderer poses it.
pub(crate) struct ModelLoad {
  pub model: StaticModel,
  pub name: WorldObjectModel,
  pub skeleton: Option<RenderModelSkeleton>,
}
