use serde::Serialize;
use xrf_renderer_contract::RenderPassCost;

/// GPU cost of a pass for agents, from [`RenderPassCost`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamePassCostReading<'a> {
  /// Name of the pass in the frame.
  pub(crate) name: &'a str,
  /// Mean GPU milliseconds a frame over the report's span. A frame without the pass counts as zero.
  pub(crate) gpu_time_ms: f32,
}

impl<'a> GamePassCostReading<'a> {
  /// Creates the reading of `cost`.
  pub fn of(cost: &'a RenderPassCost) -> Self {
    Self {
      name: &cost.name,
      gpu_time_ms: cost.gpu_time,
    }
  }
}
