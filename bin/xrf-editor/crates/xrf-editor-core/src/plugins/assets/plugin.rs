use tauri::Runtime;
use tauri::plugin::TauriPlugin;

/// Plugin of the asset roots. The application manages the `AssetMountState` it uses.
pub struct AssetsPlugin;

impl AssetsPlugin {
  /// Creates the plugin.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::assets::builder().build()
  }
}
