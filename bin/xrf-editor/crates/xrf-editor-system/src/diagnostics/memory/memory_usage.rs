use serde::Serialize;
use xrf_process::{Process, ProcessMemory};

use crate::diagnostics::memory::{GpuMemoryUsage, WebviewProcess, WebviewProcessMemory};

/// Memory of the application, its webview and its GPU use at one instant.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MemoryUsage {
  /// Memory of the backend process.
  pub application: ProcessMemory,
  /// Memory of every running webview process, in the order WebView2 lists them.
  pub webview: Vec<WebviewProcessMemory>,
  /// GPU memory of the application; absent while no renderer runs.
  pub gpu: Option<GpuMemoryUsage>,
}

impl MemoryUsage {
  /// Reads the memory of the backend and of each webview process, beside the given GPU reading. Returns `None` when the
  /// backend cannot be read, and off Windows, where the webview's processes are not listed and the sum would lack them.
  pub(crate) fn read(processes: &[WebviewProcess], gpu: Option<GpuMemoryUsage>) -> Option<Self> {
    if !cfg!(windows) {
      return None;
    }

    Some(Self {
      application: Process::current().read_memory().ok()?,
      // A process that exited since the listing is left out.
      webview: processes
        .iter()
        .filter_map(|process| {
          Process::new(process.pid)
            .read_memory()
            .ok()
            .map(|memory| WebviewProcessMemory {
              kind: process.kind,
              pid: process.pid,
              memory,
            })
        })
        .collect(),
      gpu,
    })
  }
}
