use std::fs;
use std::path::PathBuf;

use serde::Deserialize;
use tauri::{AppHandle, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::transport::TransportResponse;

use crate::viewer::LevelViewerDirectory;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelsReadScreenshotRequest {
  path: PathBuf,
}

/// A screenshot of the screenshots directory as it is stored, for the page to show.
pub(crate) async fn levels_read_screenshot(
  app: AppHandle,
  request: LevelsReadScreenshotRequest,
) -> TauriResult<TransportResponse> {
  let LevelsReadScreenshotRequest { path } = request;

  LevelViewerDirectory::require_screenshot(&app.state::<EditorDirectories>(), &path)?;

  let png: Vec<u8> = app
    .state::<ExecutionState>()
    .run_blocking("Reading a screenshot", move || {
      fs::read(&path).map_err(|error| format!("Failed to read the screenshot '{}': {error}", path.display()))
    })
    .await??;

  Ok(TransportResponse::png(png))
}
