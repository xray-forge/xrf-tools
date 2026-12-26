use std::path::Path;
use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_externs::{ExternFormat, ExternsProject};

use crate::project::ExternsProjects;

/// Writes the manifest of every extern of the project `session_id` holds to `path`, in the format of its extension.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "export_manifest")]
pub(crate) async fn externs_export_manifest(
  session_id: SessionId,
  path: &str,
  projects: State<'_, ExternsProjects>,
) -> TauriResult<()> {
  log::info!("Exporting xr externs manifest: {path}");

  let project: Arc<SessionSnapshot<ExternsProject>> = projects.require(session_id)?;
  let destination: &Path = Path::new(path);
  let format: ExternFormat = ExternFormat::from_extension(destination)?;

  project.manifest.write(destination, format, None).map_err(String::from)
}
