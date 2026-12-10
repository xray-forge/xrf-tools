use xrf_renderer_contract::{RenderModelSkeleton, StaticModel};

use crate::level::streaming::objects::models::model_name::ModelName;

/// Model packed by a loader thread: its visual and pose, and the skeleton when the renderer poses it.
pub(crate) struct ModelLoad {
  pub model: StaticModel,
  pub name: ModelName,
  pub skeleton: Option<RenderModelSkeleton>,
}
