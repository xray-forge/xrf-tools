use serde::Serialize;
use xrf_renderer_contract::RenderMemoryReport;

/// Dedicated GPU memory of the application's process, and the share the renderer allocated.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GpuMemoryUsage {
  /// Bytes the process uses, including DLSS and the driver, as Task Manager's dedicated GPU memory column shows. Absent
  /// when the driver does not report it.
  pub used: Option<u64>,
  /// Bytes the system currently lets the process use; absent when the driver does not report it.
  pub budget: Option<u64>,
  /// Bytes allocated by the renderer; absent when the backend does not count them.
  pub allocated: Option<u64>,
}

impl From<&RenderMemoryReport> for GpuMemoryUsage {
  fn from(report: &RenderMemoryReport) -> Self {
    Self {
      used: report.used,
      budget: report.budget,
      allocated: report.allocated,
    }
  }
}
