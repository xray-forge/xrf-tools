use crate::level::streaming::objects::models::model_load::ModelLoad;

/// Result of one visual batch; empty when the batch could not be read.
#[derive(Default)]
pub(crate) struct ModelBatch {
  /// Number of visuals requested, some of which may have given no model.
  pub asked: u32,
  pub models: Vec<ModelLoad>,
}
