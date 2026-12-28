use crate::report::device::render_device_loss::RenderDeviceLoss;
use crate::report::device::render_device_report::RenderDeviceReport;

/// Receiver of changes to the GPU the renderer draws on.
pub trait RenderDeviceSink: Send + Sync + 'static {
  /// Receives the device in use, or `None` before the renderer started one or after it released it.
  fn send(&self, device: Option<&RenderDeviceReport>);

  /// Receives the loss of the device, before the renderer releases it and starts another. A sink that does not
  /// override this ignores it.
  fn lose(&self, _loss: &RenderDeviceLoss) {}

  /// Receives the end of a start: the renderer can draw, or the reason that it cannot, after which it tries again. A
  /// sink that does not override this ignores it.
  fn start(&self, _outcome: Result<(), &str>) {}
}
