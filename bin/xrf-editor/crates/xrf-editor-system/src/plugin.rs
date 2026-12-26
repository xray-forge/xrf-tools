use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};

use crate::diagnostics::MachineProbeState;
use crate::diagnostics::memory::WebviewProcessProbe;

/// Plugin of the desktop integration that belongs to no single editor.
pub struct SystemPlugin;

impl SystemPlugin {
  /// Creates the plugin, which manages its probes at setup.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::system::builder()
      .setup(|application, _| {
        application.manage(MachineProbeState::new());
        application.manage(WebviewProcessProbe::new(application.clone()));

        Ok(())
      })
      .build()
  }
}
