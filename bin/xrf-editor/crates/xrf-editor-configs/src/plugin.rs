use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionScopes;

use crate::project::{ConfigsProjects, OpenedConfigsProject};

/// The `configs` plugin: browses configs projects, following commits, and verifies, formats and checks configs as jobs.
pub struct ConfigsPlugin;

impl ConfigsPlugin {
  /// Builds the plugin, which manages its projects during setup.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::configs::builder()
      .setup(|application, _| {
        // A project is read again on the pool after a commit changes a config it read, since an installation has many
        // configs.
        application.manage(
          ConfigsProjects::new("configs project", &application.state::<SessionScopes>()).with_deferred_derivation(
            &application.state::<AssetMountState>(),
            application.state::<ExecutionState>().get_pool(),
            OpenedConfigsProject::derive,
          ),
        );

        Ok(())
      })
      .build()
  }
}
