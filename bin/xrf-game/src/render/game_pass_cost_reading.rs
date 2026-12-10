use serde::Serialize;
use xrf_renderer_contract::RenderPassCost;

/// One pass's GPU cost as agents read it, named with its unit, as [`RenderPassCost`] keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GamePassCostReading<'a> {
  /// The pass, as the frame names it.
  pub name: &'a str,
  /// Mean GPU milliseconds a frame over the report's span, a frame it did not run in counting nought.
  pub gpu_time_ms: f32,
}

impl<'a> GamePassCostReading<'a> {
  /// Creates the reading of `cost`.
  pub(crate) fn of(cost: &'a RenderPassCost) -> Self {
    Self {
      name: &cost.name,
      gpu_time_ms: cost.gpu_time,
    }
  }
}
