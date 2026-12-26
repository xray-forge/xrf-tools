use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::session::SessionScopes;

use crate::file::SpawnFiles;

/// Plugin `spawn`: opens, reads and saves spawn files, and runs spawn builds and conversions as jobs.
pub struct SpawnPlugin;

impl SpawnPlugin {
  /// Creates the plugin, which manages [`SpawnFiles`].
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::spawn::builder()
      .setup(|application, _| {
        application.manage(SpawnFiles::new("spawn file", &application.state::<SessionScopes>()));

        Ok(())
      })
      .build()
  }
}
