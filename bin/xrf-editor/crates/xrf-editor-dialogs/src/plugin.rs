use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::session::SessionScopes;

use crate::project::DialogProjects;

/// Plugin `dialogs`: opens dialogs projects and reads each dialog with its phrases.
pub struct DialogsPlugin;

impl DialogsPlugin {
  /// Creates the plugin, which manages [`DialogProjects`].
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::dialogs::builder()
      .setup(|application, _| {
        application.manage(DialogProjects::new(
          "dialogs project",
          &application.state::<SessionScopes>(),
        ));

        Ok(())
      })
      .build()
  }
}
