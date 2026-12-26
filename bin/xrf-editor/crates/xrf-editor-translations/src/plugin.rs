use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::SessionScopes;

use crate::project::{TranslationProjectRead, TranslationProjects};

/// The `translations` plugin: edits and saves translation projects, following commits, and verifies, formats, builds
/// and imports them as jobs.
pub struct TranslationsPlugin;

impl TranslationsPlugin {
  /// Builds the plugin, which manages its projects during setup.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::translations::builder()
      .setup(|application, _| {
        // An open project is read again when a commit, its own save included, changes a file it read.
        application.manage(
          TranslationProjects::new("translations project", &application.state::<SessionScopes>())
            .with_derivation(&application.state::<AssetMountState>(), TranslationProjectRead::derive),
        );

        Ok(())
      })
      .build()
  }
}
