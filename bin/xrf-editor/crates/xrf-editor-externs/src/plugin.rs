use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::session::SessionScopes;

use crate::project::ExternsProjects;

/// The `externs` plugin: the scripts projects whose externs a tool browses and writes manifests of.
pub struct ExternsPlugin;

impl ExternsPlugin {
  /// The plugin, its projects managed as it sets up.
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
