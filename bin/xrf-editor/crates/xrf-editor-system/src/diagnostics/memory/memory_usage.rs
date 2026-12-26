use serde::Serialize;

use crate::diagnostics::memory::{GpuMemoryUsage, ProcessMemory, WebviewProcess, WebviewProcessMemory};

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
  /// Reads the memory of the backend `pid` and of each webview process, beside the given GPU reading. Returns `None` on
  /// platforms where a process cannot be read.
  pub(crate) fn read(pid: u32, processes: &[WebviewProcess], gpu: Option<GpuMemoryUsage>) -> Option<Self> {
    Some(Self {
      application: ProcessMemory::read(pid)?,
      // A process that exited since the listing is left out.
      webview: processes
        .iter()
        .filter_map(|process| {
          ProcessMemory::read(process.pid).map(|memory| WebviewProcessMemory {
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
