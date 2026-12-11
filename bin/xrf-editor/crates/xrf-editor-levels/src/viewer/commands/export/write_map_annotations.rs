use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::level::{LevelAnswer, SelectedLevels};
use crate::viewer::LevelViewerDirectory;
use crate::viewer::export::map::annotations::{AnnotationCanvas, LevelAnnotations, MapAnnotationsWriteRequest};

/// Draw the open level's annotations over one of its level maps and write them beside it as an SVG; answers the SVG.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "write_map_annotations")]
pub(crate) async fn levels_write_map_annotations(
  session_id: SessionId,
  request: MapAnnotationsWriteRequest,
  levels: State<'_, SelectedLevels>,
  directories: State<'_, EditorDirectories>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<String>> {
  LevelViewerDirectory::require_screenshot(&directories, &request.path)?;
  request.area.require_ground().map_err(|error| error.to_string())?;

  LevelAnswer::read(
    &levels,
    &assets,
    &execution,
    session_id,
    "Drawing a level map's annotations",
    move |current, search| {
      AnnotationCanvas::over_map(&request)?.write(
        &LevelAnnotations::read(current, search).map_err(|error| error.to_string())?,
        &LevelViewerDirectory::get_annotations_path(&request.path),
      )
    },
  )
  .await
}
