use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionScopes;

use crate::browse::{ArchiveSubject, ArchiveSubjects};

/// Plugin `archives`: browses, reads, describes and extracts volume sets and game directories, and packs, patches and
/// unpacks trees as jobs.
pub struct ArchivesPlugin;

impl ArchivesPlugin {
  /// Creates the plugin, which manages the open subjects and lists a world again after a commit changes what it read.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::archives::builder()
      .setup(|application, _| {
        application.manage(
          ArchiveSubjects::new("archive subject", &application.state::<SessionScopes>()).with_deferred_derivation(
            &application.state::<AssetMountState>(),
            application.state::<ExecutionState>().get_pool(),
            ArchiveSubject::derive,
          ),
        );

        Ok(())
      })
      .build()
  }
}
