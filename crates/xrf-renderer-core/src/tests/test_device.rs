use std::sync::OnceLock;

use xrf_testing::GpuRequirement;

use crate::device::GpuInstances;

/// Returns the device every test of the process shares, since starting one takes longer than most tests.
///
/// A test takes its own (`create_own_device`) when it destroys the device, reads the device's counters, or needs a
/// callback run by the time its wait for the GPU returns: on the shared one another test's wait may take the callback
/// and run it later. A buffer is marked mapped before the wait returns either way.
///
/// Returns `None` with a message on a machine without a hardware or software adapter (WARP under D3D12).
pub(crate) fn create_device() -> Option<(wgpu::Device, wgpu::Queue)> {
  static SHARED: OnceLock<Option<(wgpu::Device, wgpu::Queue)>> = OnceLock::new();

  accept(SHARED.get_or_init(start).clone())
}

/// Returns a device as `create_device` does, one no other test uses.
pub(crate) fn create_own_device() -> Option<(wgpu::Device, wgpu::Queue)> {
  accept(start())
}

fn accept(started: Option<(wgpu::Device, wgpu::Queue)>) -> Option<(wgpu::Device, wgpu::Queue)> {
  if started.is_none() {
    GpuRequirement::skip_without_device("no GPU to execute the graph on");
  }

  started
}

/// Starts a device on the first backend with an adapter.
fn start() -> Option<(wgpu::Device, wgpu::Queue)> {
  for backends in [wgpu::Backends::DX12, wgpu::Backends::VULKAN, wgpu::Backends::PRIMARY] {
    let mut descriptor: wgpu::InstanceDescriptor = wgpu::InstanceDescriptor::new_without_display_handle();

    descriptor.backends = backends;

    let instance: wgpu::Instance = GpuInstances::create(|| wgpu::Instance::new(descriptor));

    for is_fallback in [false, true] {
      let Ok(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: is_fallback,
        apply_limit_buckets: false,
      })) else {
        continue;
      };

      // Timestamps are requested when available, so the graph's timer has something to time.
      let features: wgpu::Features =
        adapter.features() & (wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS);

      if let Ok(pair) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: features,
        ..Default::default()
      })) {
        return Some(pair);
      }
    }
  }

  None
}
