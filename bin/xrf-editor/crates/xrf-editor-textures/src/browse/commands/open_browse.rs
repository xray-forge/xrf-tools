use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionOpening, SessionSnapshot};
use xrf_vfs::XrayRoots;

use crate::browse::{TextureBrowses, TextureCatalog, TextureCatalogMode};

/// Open a root set and list every texture it holds, read fresh as an open a person makes is.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "open_browse")]
pub(crate) async fn textures_open_browse(
  session_id: SessionId,
  roots: XrayRoots,
  mode: TextureCatalogMode,
  browses: State<'_, TextureBrowses>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<Arc<SessionSnapshot<TextureCatalog>>> {
  log::info!("Opening textures in: {} as {mode:?}", roots.describe());

  let opening: SessionOpening<TextureCatalog> = browses.begin_open(session_id)?;
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Opening textures", move || {
      opening.commit(TextureCatalog::list(&assets.search_fresh(&roots)?, roots, mode))
    })
    .await?
}
