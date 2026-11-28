use std::sync::Arc;

use xrf_renderer::{RenderModelSkeleton, StaticModel};

/// One model a loader thread packed for the scene: the visual it was read from, and the skeleton it is posed by where
/// the renderer poses it.
pub(crate) struct ModelLoad {
  pub model: StaticModel,
  pub name: Arc<str>,
  pub skeleton: Option<RenderModelSkeleton>,
}
