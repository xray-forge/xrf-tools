use tauri::Runtime;
use tauri::plugin::TauriPlugin;

/// The `items` plugin: the inventory items a tree's configs declare.
pub struct ItemsPlugin;

impl ItemsPlugin {
  /// The plugin, which holds no state of its own.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::items::builder().build()
  }
}
