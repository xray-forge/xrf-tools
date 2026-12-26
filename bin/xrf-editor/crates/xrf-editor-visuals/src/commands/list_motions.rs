use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::model::VisualModels;

/// Lists the names of every motion the open visual can play, read on the pool.
///
/// The list is separate from `open_model` because it reads each referenced animation file, about 50 ms each against a
/// 70 ms open. The open already tells from the references whether the visual animates.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_motions")]
pub(crate) async fn visuals_list_motions(
  session_id: SessionId,
  models: State<'_, VisualModels>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<Vec<String>>> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  models
    .read_on_pool(&execution, session_id, "Listing a visual's motions", move |current| {
      let Some(motions) = current.model.motions.as_ref() else {
        // Without a bind pose there is nothing to pose, so no motion could play.
        return Ok(Vec::new());
      };
      let names: Vec<String> = motions.list_names(
        &assets.search(&current.description.roots)?,
        &current.description.dependencies,
      );

      log::info!(
        "Listed {} motions for: {}",
        names.len(),
        current.description.source.label()
      );

      Ok(names)
    })
    .await
}
