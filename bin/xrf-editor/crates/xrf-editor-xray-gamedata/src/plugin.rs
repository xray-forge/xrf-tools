use tauri::Runtime;
use tauri::plugin::TauriPlugin;

/// Plugin `xray-gamedata`: verifies whole gamedata projects and converts between a gamedata and its rawdata.
pub struct XrayGamedataPlugin;

impl XrayGamedataPlugin {
  /// Creates the plugin, which holds no state.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::xray_gamedata::builder().build()
  }
}
