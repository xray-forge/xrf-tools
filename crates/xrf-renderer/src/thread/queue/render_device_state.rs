use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_dlss::Dlss;
use xrf_renderer_contract::{RenderDeviceLoss, RenderDeviceReport, RenderDeviceSink};

use crate::context::gpu_context::GpuContext;
use crate::context::gpu_memory_budget::GpuMemoryBudget;

/// Device in use by a queue's render threads, kept across threads, with a sink that is told of changes.
#[derive(Default)]
pub(crate) struct RenderDeviceState {
  device: Mutex<Option<RenderDeviceReport>>,
  sink: Option<Arc<dyn RenderDeviceSink>>,
}

impl RenderDeviceState {
  /// Creates a state that reports changes to `sink`.
  pub(crate) fn new(sink: Option<Arc<dyn RenderDeviceSink>>) -> Self {
    Self {
      device: Mutex::default(),
      sink,
    }
  }

  /// Returns the device in use, or `None` while no GPU is started.
  pub(crate) fn get(&self) -> Option<RenderDeviceReport> {
    self.lock().clone()
  }

  /// Records the device in use, or none, and tells the sink when it changed.
  ///
  /// The device is compared before a report is built, so publishing the same one every frame allocates nothing.
  pub(crate) fn publish(&self, context: Option<(&GpuContext, Option<&Dlss>)>) {
    let mut device: MutexGuard<'_, Option<RenderDeviceReport>> = self.lock();
    let is_same: bool = match (device.as_ref(), context) {
      (Some(device), Some((context, dlss))) => context.is_reported_by(device, dlss),
      (None, None) => true,
      _ => false,
    };

    if is_same {
      return;
    }

    let next: Option<RenderDeviceReport> = context.map(|(context, dlss)| context.report(dlss));

    device.clone_from(&next);
    drop(device);

    // The lock is released first, so a sink that reads the device back sees the new one.
    if let Some(sink) = &self.sink {
      sink.send(next.as_ref());
    }
  }

  /// Tells the sink why the device in use was lost, if `context` was, with its last known `memory`.
  pub(crate) fn tell_loss(&self, context: &GpuContext, memory: Option<GpuMemoryBudget>) {
    let (Some(sink), Some(device), Some(reason)) = (&self.sink, self.get(), context.describe_loss()) else {
      return;
    };
    sink.lose(&RenderDeviceLoss {
      device,
      reason,
      used: memory.map(|memory| memory.used),
      budget: memory.map(|memory| memory.budget),
    });
  }

  /// Tells the sink the `outcome` of a start.
  pub(crate) fn tell_start(&self, outcome: Result<(), &str>) {
    if let Some(sink) = &self.sink {
      sink.start(outcome);
    }
  }

  fn lock(&self) -> MutexGuard<'_, Option<RenderDeviceReport>> {
    self.device.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
