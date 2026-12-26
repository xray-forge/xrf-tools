//! Machine and runtime the application runs on.

use std::thread;

use serde::Serialize;
use sysinfo::{MemoryRefreshKind, System};

/// Machine and runtime facts that stay the same while the application runs.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HostInfo {
  /// Tauri version the application was built with.
  pub tauri_version: &'static str,
  /// Installed webview runtime version; absent when it cannot be read, such as on Windows without WebView2.
  pub webview_version: Option<String>,
  /// Name of the operating system, such as `Windows` or `Ubuntu`.
  pub os_name: Option<String>,
  /// Version of the operating system.
  pub os_version: Option<String>,
  /// Kernel version, which on Windows is the build number.
  pub kernel_version: Option<String>,
  /// Architecture of the processor, which can differ from the application's build target.
  pub arch: String,
  /// Number of logical processors, which sizes the worker pool; zero when it cannot be read.
  pub cpu_count: u32,
  /// Number of physical cores; absent when the platform does not report it.
  pub physical_core_count: Option<u32>,
  /// Physical memory of the machine in bytes; zero when it cannot be read.
  pub total_memory: u64,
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
      os_name: System::name().ok(),
      os_version: System::os_version().ok(),
      kernel_version: System::kernel_version().ok(),
      arch: System::cpu_arch(),
      cpu_count: Self::count_logical_cpus(),
      physical_core_count: System::physical_core_count().ok().map(|it| it as u32),
      total_memory: Self::read_total_memory(),
      pid: std::process::id(),
    }
  }

  /// Returns the number of logical processors available to this process, or zero when it cannot be read.
  fn count_logical_cpus() -> u32 {
    thread::available_parallelism().map_or(0, |it| it.get() as u32)
  }

  /// Returns the machine's physical memory in bytes, or zero when it cannot be read.
  fn read_total_memory() -> u64 {
    System::new().map_or(0, |mut system| {
      system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());

      system.total_memory()
    })
  }
}
