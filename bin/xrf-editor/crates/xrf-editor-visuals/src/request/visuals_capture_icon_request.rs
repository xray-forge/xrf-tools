use serde::Deserialize;
use xrf_renderer_contract::{RenderObjectCapture, RenderViewportId};

/// Which viewport's model to take an icon of, and how.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VisualsCaptureIconRequest {
  pub viewport: RenderViewportId,
  pub capture: RenderObjectCapture,
}
