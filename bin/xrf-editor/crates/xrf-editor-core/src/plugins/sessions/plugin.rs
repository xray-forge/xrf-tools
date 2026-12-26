use tauri::Runtime;
use tauri::plugin::TauriPlugin;

/// Plugin that binds sessions to tools and releases what a tool or page left open.
pub struct SessionsPlugin;

impl SessionsPlugin {
  /// Creates the plugin.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::sessions::builder().build()
  }
}
