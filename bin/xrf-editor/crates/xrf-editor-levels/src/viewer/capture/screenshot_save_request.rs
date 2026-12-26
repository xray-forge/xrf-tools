use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RenderScreenshot, RenderViewportId};

/// Request to capture a viewport as `screenshot` describes, into a PNG of the level viewer's screenshots directory.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScreenshotSaveRequest {
  pub viewport: RenderViewportId,
  pub path: PathBuf,
  pub screenshot: RenderScreenshot,
}
