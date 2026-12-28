use crate::report::device::render_device_report::RenderDeviceReport;

/// Loss of the GPU the renderer drew on, as after a hang, a driver fault or a driver update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderDeviceLoss {
  /// GPU that was lost.
  pub device: RenderDeviceReport,
  /// Reason, as the graphics API and the driver tell it.
  pub reason: String,
  /// Bytes of the GPU's own memory that the process used shortly before; `None` where nothing was read yet.
  pub used: Option<u64>,
  /// Bytes of that memory the system let the process use.
  pub budget: Option<u64>,
}
