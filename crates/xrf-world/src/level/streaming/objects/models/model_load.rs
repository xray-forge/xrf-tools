use xrf_renderer::{RenderModelSkeleton, StaticModel};

use crate::level::streaming::objects::models::model_name::ModelName;

/// One model a loader thread packed for the scene: the visual and pose it was read as, and the skeleton it is posed by
/// where the renderer poses it.
pub(crate) struct ModelLoad {
  pub model: StaticModel,
  pub name: ModelName,
  pub skeleton: Option<RenderModelSkeleton>,
}
