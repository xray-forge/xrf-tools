use xrf_renderer_contract::RenderMemoryReport;

use crate::readout::devtools_process_memory::DevtoolsProcessMemory;

/// Readout memory line, such as `Commit  1.8 GB · WS  1.2 GB · VRAM  3.1 / 15.2 GB`. Commit is private memory charged
/// to the process, resident or paged (Task Manager's "Commit size"), which leaks grow; WS is the resident private
/// working set (Task Manager's "Memory"). On macOS commit is the physical footprint (Activity Monitor's "Memory") and
/// WS is a dash. Then GPU memory used against the driver's budget, or the renderer allocator's figure, in gibibytes to
/// one decimal in fixed-width fields, with a dash for unread figures.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct DevtoolsMemoryLine {
  /// Process committed and resident bytes, each `None` when unreadable.
  pub process: DevtoolsProcessMemory,
  /// GPU memory used by the process, per the driver; `None` when not reported.
  pub gpu_used: Option<u64>,
  /// GPU memory budget for the process, per the driver; `None` when not reported.
  pub gpu_budget: Option<u64>,
  /// Bytes held by the renderer's allocator; `None` when the backend reports none.
  pub renderer: Option<u64>,
}

impl DevtoolsMemoryLine {
  /// Bytes per gibibyte, as Task Manager counts gigabytes.
  const GIBIBYTE: f64 = 1024.0 * 1024.0 * 1024.0;

  /// Figure field width in characters, up to 99.9 GiB; larger values widen it.
  const WIDTH: usize = 4;

  /// Placeholder for unread figures.
  const UNREAD: &'static str = "–";

  /// Creates the line from `process` memory and the latest report's GPU `memory`.
  pub(crate) fn of(process: DevtoolsProcessMemory, memory: &RenderMemoryReport) -> Self {
    Self {
      process,
      gpu_used: memory.used,
      gpu_budget: memory.budget,
      renderer: memory.allocated,
    }
  }

  /// Formats the line: GPU usage against budget when both are reported, usage alone without a budget, the renderer
  /// allocator otherwise, and a dash when nothing was read.
  pub(crate) fn describe(&self) -> String {
    let gpu: String = match (self.gpu_used, self.gpu_budget, self.renderer) {
      (Some(_), Some(_), _) => format!(
        "VRAM {} / {} GB",
        Self::format(self.gpu_used),
        Self::format(self.gpu_budget)
      ),
      (None, _, Some(_)) => format!("Renderer GPU {} GB", Self::format(self.renderer)),
      _ => format!("VRAM {} GB", Self::format(self.gpu_used)),
    };

    format!(
      "Commit {} GB · WS {} GB · {gpu}",
      Self::format(self.process.committed),
      Self::format(self.process.working_set)
    )
  }

  /// Formats `bytes` as gibibytes to one decimal, right-aligned in `WIDTH`; a dash when unread.
  fn format(bytes: Option<u64>) -> String {
    match bytes {
      Some(bytes) => format!("{:>width$.1}", bytes as f64 / Self::GIBIBYTE, width = Self::WIDTH),
      None => format!("{:>width$}", Self::UNREAD, width = Self::WIDTH),
    }
  }
}
