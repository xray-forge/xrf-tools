use xrf_renderer::RenderMemoryReport;

use crate::readout::developer_process_memory::DeveloperProcessMemory;

/// The readout's line of memory, as `Commit  1.8 GB · WS  1.2 GB · VRAM  3.1 / 15.2 GB`: what the process has committed
/// of its own memory, the pages charged to it alone whether resident or paged out (Task Manager's "Commit size"), which
/// a leak grows whatever the system pages, and its private working set, those pages resident now (Task Manager's
/// "Memory"), which falls as the system pages them out; then what the process holds of the GPU's own memory against
/// what the system lets it hold there, as the driver tells both, else what the renderer's allocator holds, named as
/// the renderer's. Each figure is in gibibytes to one decimal in a field of fixed width, so the line keeps its width as
/// its digits change; a figure not read is a dash in its field.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct DeveloperMemoryLine {
  /// Bytes the process has committed of its own memory and holds resident, each none where it could not be read.
  pub process: DeveloperProcessMemory,
  /// Bytes the process holds of the GPU's own memory, as the driver tells; none where it tells nothing.
  pub gpu_used: Option<u64>,
  /// Bytes the system lets the process hold of the GPU's own memory, as the driver tells; none where it tells nothing.
  pub gpu_budget: Option<u64>,
  /// Bytes the renderer's allocator holds for what it made; none where the backend reports none.
  pub renderer: Option<u64>,
}

impl DeveloperMemoryLine {
  /// Bytes in a gibibyte, as the line shows memory, as Task Manager counts its gigabytes.
  const GIBIBYTE: f64 = 1024.0 * 1024.0 * 1024.0;

  /// Characters a figure takes, room for 99.9 gibibytes; a larger one widens its field.
  const WIDTH: usize = 4;

  /// What a figure not read shows in place of its number.
  const UNREAD: &'static str = "–";

  /// The line of what `process` holds of its own memory and of what `memory`, the latest frame report's, holds of the
  /// GPU's.
  pub(crate) fn of(process: DeveloperProcessMemory, memory: &RenderMemoryReport) -> Self {
    Self {
      process,
      gpu_used: memory.used,
      gpu_budget: memory.budget,
      renderer: memory.allocated,
    }
  }

  /// The line as the readout shows it: the GPU's figure against its budget where the driver tells both, alone where it
  /// tells no budget, the renderer's own where it tells neither, a dash where nothing was read.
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

  /// `bytes` in gibibytes to one decimal, right-aligned in a field `WIDTH` wide; a dash in it where none was read.
  fn format(bytes: Option<u64>) -> String {
    match bytes {
      Some(bytes) => format!("{:>width$.1}", bytes as f64 / Self::GIBIBYTE, width = Self::WIDTH),
      None => format!("{:>width$}", Self::UNREAD, width = Self::WIDTH),
    }
  }
}
