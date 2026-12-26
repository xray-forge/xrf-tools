use tauri::Runtime;
use tauri::plugin::TauriPlugin;

/// Plugin that lists, watches and cancels the registry's jobs.
pub struct JobsPlugin;

impl JobsPlugin {
  /// Creates the plugin.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::jobs::builder().build()
  }
}
