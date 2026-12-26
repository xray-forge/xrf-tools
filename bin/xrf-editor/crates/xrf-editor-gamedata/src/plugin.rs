use tauri::Runtime;
use tauri::plugin::TauriPlugin;

/// Plugin `gamedata`: verifies whole gamedata projects and converts between a gamedata and its rawdata.
pub struct GamedataPlugin;

impl GamedataPlugin {
  /// Creates the plugin, which holds no state.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::gamedata::builder().build()
  }
}
