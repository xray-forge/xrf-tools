use serde::Serialize;
use xrf_renderer_contract::RenderGroupCost;

/// One frame graph encode group's cost as agents read it: mean milliseconds a frame over the report's span, named with
/// their unit, as [`RenderGroupCost`] keeps them.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameGroupCostReading<'a> {
  /// The group, as the frame graph names it.
  pub name: &'a str,
  /// Recording its passes.
  pub record_ms: f32,
  /// wgpu's encoding of what was recorded.
  pub finish_ms: f32,
}

impl<'a> GameGroupCostReading<'a> {
  /// Creates the reading of `cost`.
  pub(crate) fn of(cost: &'a RenderGroupCost) -> Self {
    Self {
      name: &cost.name,
      record_ms: cost.record,
      finish_ms: cost.finish,
    }
  }
}
