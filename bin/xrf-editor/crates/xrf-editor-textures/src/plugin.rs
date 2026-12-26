use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::session::SessionScopes;

use crate::browse::TextureBrowses;
use crate::encoding::TextureDocuments;

/// The `textures` plugin: browsing, describing, editing and re-encoding textures, and showing one on a body in a
/// viewport.
pub struct TexturesPlugin;

impl TexturesPlugin {
  /// Builds the plugin. Its setup manages the browses and documents, each closed with its owner scope.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::textures::builder()
      .setup(|application, _| {
        let scopes = application.state::<SessionScopes>();

        application.manage(TextureBrowses::new("texture browse", &scopes));
        application.manage(TextureDocuments::new("texture document", &scopes));

        Ok(())
      })
      .build()
  }
}
