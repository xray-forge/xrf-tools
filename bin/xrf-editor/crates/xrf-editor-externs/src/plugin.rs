use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::session::SessionScopes;

use crate::project::ExternsProjects;

/// Plugin `externs`: opens scripts projects, reads their externs and writes manifests of them.
pub struct ExternsPlugin;

impl ExternsPlugin {
  /// Creates the plugin, which manages [`ExternsProjects`].
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::externs::builder()
      .setup(|application, _| {
        application.manage(ExternsProjects::new(
          "exports project",
          &application.state::<SessionScopes>(),
        ));

        Ok(())
      })
      .build()
  }
}
