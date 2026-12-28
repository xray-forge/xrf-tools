//! Machine and runtime the application runs on.

use serde::Serialize;
use xrf_machine_info::MachineInfo;

/// Machine and runtime facts that stay the same while the application runs.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HostInfo {
  /// Tauri version the application was built with.
  pub tauri_version: &'static str,
  /// Installed webview runtime version; absent when it cannot be read, such as on Windows without WebView2.
  pub webview_version: Option<String>,
  /// Machine the application runs on.
  #[serde(flatten)]
  pub machine: MachineInfo,
  /// Process identifier of the application, as a task manager shows it.
  pub pid: u32,
}

impl HostInfo {
  /// Reads the machine and runtime facts.
  pub(crate) fn read() -> Self {
    Self {
      tauri_version: tauri::VERSION,
      // Useful in a bug report, because rendering faults often come from the installed webview runtime.
      webview_version: tauri::webview_version().ok(),
      machine: MachineInfo::read(),
      pid: std::process::id(),
    }
  }
}
