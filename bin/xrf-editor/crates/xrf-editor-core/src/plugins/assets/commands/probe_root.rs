use tauri::State;
use xrf_vfs::XrayRootProbe;

use crate::execution::ExecutionState;
use crate::tauri_result::TauriResult;

/// Describes the kind of root at a path by scanning its directory, without mounting it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "probe_root")]
pub(crate) async fn assets_probe_root(
  path: String,
  execution: State<'_, ExecutionState>,
) -> TauriResult<XrayRootProbe> {
  execution
    .run_blocking("Probing a root", move || {
      let probe: XrayRootProbe = XrayRootProbe::describe(&path);

      log::info!("Probed root {path}: {:?} with {} mount(s)", probe.kind, probe.mounts);

      probe
    })
    .await
}
