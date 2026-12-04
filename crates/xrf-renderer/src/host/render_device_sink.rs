use crate::contract::report::device::render_device_report::RenderDeviceReport;

/// Where the renderer tells its host the GPU it draws on, as that changes: in the application, every page watching it.
pub trait RenderDeviceSink: Send + Sync + 'static {
  /// Tells the device drawn on now, or none once the renderer let its GPU go or before it started one.
  fn send(&self, device: Option<&RenderDeviceReport>);
}
