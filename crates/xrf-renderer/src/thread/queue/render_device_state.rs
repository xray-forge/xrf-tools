use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_dlss::Dlss;

use crate::context::gpu_context::GpuContext;
use crate::contract::report::device::render_device_report::RenderDeviceReport;
use crate::host::render_device_sink::RenderDeviceSink;

/// The device every render thread a queue starts draws on, kept across threads, and the host told as it changes.
#[derive(Default)]
pub(crate) struct RenderDeviceState {
  device: Mutex<Option<RenderDeviceReport>>,
  sink: Option<Arc<dyn RenderDeviceSink>>,
}

impl RenderDeviceState {
  /// The state telling `sink` of each change.
  pub(crate) fn new(sink: Option<Arc<dyn RenderDeviceSink>>) -> Self {
    Self {
      device: Mutex::default(),
      sink,
    }
  }

  /// The device drawn on now; none while no GPU is started.
  pub(crate) fn get(&self) -> Option<RenderDeviceReport> {
    self.lock().clone()
  }

  /// Records `context` with `dlss` as the device drawn on, or none for `None`, telling the sink where it changed. The
  /// device is compared before a report is made, so a frame publishing the same one allocates nothing.
  pub(crate) fn publish(&self, context: Option<(&GpuContext, Option<&Dlss>)>) {
    let mut device: MutexGuard<'_, Option<RenderDeviceReport>> = self.lock();
    let is_same: bool = match (device.as_ref(), context) {
      (Some(device), Some((context, dlss))) => device.is_of(context, dlss),
      (None, None) => true,
      _ => false,
    };

    if is_same {
      return;
    }

    let next: Option<RenderDeviceReport> = context.map(|(context, dlss)| RenderDeviceReport::of(context, dlss));

    device.clone_from(&next);
    drop(device);

    // Told after the lock is let go: a sink that reads the device back finds the one it is told.
    if let Some(sink) = &self.sink {
      sink.send(next.as_ref());
    }
  }

  fn lock(&self) -> MutexGuard<'_, Option<RenderDeviceReport>> {
    self.device.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
