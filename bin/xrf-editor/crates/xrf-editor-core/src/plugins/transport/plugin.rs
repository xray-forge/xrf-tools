use tauri::Runtime;
use tauri::plugin::TauriPlugin;

/// Plugin that returns the transport's endpoint. The application starts the transport itself.
pub struct TransportPlugin;

impl TransportPlugin {
  /// Creates the plugin.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::transport::builder().build()
  }
}
