use serde::Serialize;
use xrf_renderer_contract::RenderGroupCost;

/// Cost of a frame graph encode group for agents, from [`RenderGroupCost`], in mean milliseconds a frame over the
/// report's span.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameGroupCostReading<'a> {
  /// Name of the group in the frame graph.
  pub(crate) name: &'a str,
  /// Recording of its passes.
  pub(crate) record_ms: f32,
  /// Encoding of the recorded passes by wgpu.
  pub(crate) finish_ms: f32,
}

impl<'a> GameGroupCostReading<'a> {
  /// Creates the reading of `cost`.
  pub fn of(cost: &'a RenderGroupCost) -> Self {
    Self {
      name: &cost.name,
      record_ms: cost.record,
      finish_ms: cost.finish,
    }
  }
}
