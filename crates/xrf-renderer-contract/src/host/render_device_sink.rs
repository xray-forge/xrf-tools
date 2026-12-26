use crate::report::device::render_device_report::RenderDeviceReport;

/// Receiver of changes to the GPU the renderer draws on.
pub trait RenderDeviceSink: Send + Sync + 'static {
  /// Receives the device in use, or `None` before the renderer started one or after it released it.
  fn send(&self, device: Option<&RenderDeviceReport>);
}
