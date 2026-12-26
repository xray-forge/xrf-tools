use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_translation::TranslationProjectDescriptor;

use crate::project::{TranslationProjectRead, TranslationProjects};
use crate::request::TranslationsOpenRequest;

/// Opens a translation project through the shared roots, reading it on the pool.
///
/// A commit that changes a file the project read makes it read again.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "open_project")]
pub(crate) async fn translations_open_project(
  request: TranslationsOpenRequest,
  projects: State<'_, TranslationProjects>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<Arc<SessionSnapshot<TranslationProjectDescriptor>>> {
  let TranslationsOpenRequest {
    session_id,
    roots,
    mode,
    prefix,
  } = request;
  let prefix: String = prefix.unwrap_or_else(|| mode.get_prefix().to_owned());

  log::info!(
    "Opening translations project: {} root(s), {:?}, '{}'",
    roots.roots.len(),
    mode,
    prefix
  );

  let read_roots = roots.clone();
  let opened: Arc<SessionSnapshot<TranslationProjectDescriptor>> = projects
    .open_followed(
      &execution,
      &assets,
      session_id,
      roots,
      "Opening a translations project",
      move |search| TranslationProjectRead::read(search, &read_roots, mode, &prefix),
    )
    .await?;

  log::info!(
    "Opened {} translation files, {} languages, {} findings, editable: {}",
    opened.files.len(),
    opened.languages.len(),
    opened.findings.len(),
    opened.is_editable
  );

  Ok(opened)
}
