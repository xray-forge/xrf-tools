use serde::Deserialize;
use xrf_renderer_contract::{RenderObjectCapture, RenderViewportId};

/// Request for an icon of the model a viewport shows.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VisualsCaptureIconRequest {
  pub viewport: RenderViewportId,
  pub capture: RenderObjectCapture,
}
