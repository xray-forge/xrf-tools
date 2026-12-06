use sysinfo::Pid;
use tauri::State;
use xrf_editor_core::TauriResult;

use crate::diagnostics::{MachineProbeState, RuntimeSnapshot};

/// Report what the application currently costs the machine, and how long it has been running.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_runtime_snapshot")]
pub(crate) async fn system_get_runtime_snapshot(state: State<'_, MachineProbeState>) -> TauriResult<RuntimeSnapshot> {
  let pid: Pid = Pid::from_u32(std::process::id());

  state.read(move |system| RuntimeSnapshot::read(system, pid)).await
}
