use tauri::Runtime;
use tauri::plugin::TauriPlugin;

/// Plugin `items`: reads the inventory items a tree's configs declare and draws their icons.
pub struct ItemsPlugin;

impl ItemsPlugin {
  /// Creates the plugin, which holds no state.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::items::builder().build()
  }
}
