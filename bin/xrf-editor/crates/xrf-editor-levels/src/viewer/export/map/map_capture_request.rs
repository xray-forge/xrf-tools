use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RenderMapCapture, RenderViewportId};

/// Request to capture a level map in a viewport into a PNG at `path`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct MapCaptureRequest {
  pub viewport: RenderViewportId,
  pub capture: RenderMapCapture,
  pub path: PathBuf,
}
