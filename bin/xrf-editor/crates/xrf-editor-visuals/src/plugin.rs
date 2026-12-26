use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::session::SessionScopes;

use crate::browse::VisualBrowses;
use crate::model::VisualModels;
use crate::pose::VisualPoses;

/// The `visuals` plugin: browses and opens models with their motions, and shows a model in a viewport.
pub struct VisualsPlugin;

impl VisualsPlugin {
  /// Builds the plugin, which manages its models, poses and browses during setup.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::visuals::builder()
      .setup(|application, _| {
        let scopes = application.state::<SessionScopes>();

        application.manage(VisualModels::new("visual model", &scopes));
        application.manage(VisualPoses::new("visual pose", &scopes));
        application.manage(VisualBrowses::new("visual browse", &scopes));

        Ok(())
      })
      .build()
  }
}
