use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_level_map_renderer::LevelMapRequest;
use xrf_renderer_contract::RenderViewportId;

/// Request to capture a level map in a viewport into a PNG at `path`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct MapCaptureRequest {
  pub viewport: RenderViewportId,
  pub map: LevelMapRequest,
  pub path: PathBuf,
}
