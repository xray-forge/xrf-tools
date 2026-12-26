use tauri::State;
use xrf_collections::HashMap;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionId;
use xrf_translation::TranslationEdit;

use crate::project::TranslationProjects;
use crate::save::{TranslationSaveOutcome, TranslationSavePlan};

/// Saves the pending edits of the project `session_id`, keyed by file and then language: every file or none.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save")]
pub(crate) async fn translations_save(
  session_id: SessionId,
  edits: HashMap<String, HashMap<String, Vec<TranslationEdit>>>,
  projects: State<'_, TranslationProjects>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<TranslationSaveOutcome> {
  let (projects, assets): (TranslationProjects, AssetMountState) = (projects.inner().clone(), assets.inner().clone());

  // Off the async runtime: the commit syncs every file to disk and updates every open session before it returns.
  execution
    .run_blocking("Saving translations", move || {
      TranslationSavePlan::save(&projects, &assets, session_id, &edits)
    })
    .await?
}
