use std::time::Instant;

use xrf_renderer_contract::RenderBackend;
use xrf_renderer_core::RenderGpu;

use crate::context::gpu_context::GpuContext;
use crate::context::lost_device::LostDevice;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_libraries::checkout_dxc;
use crate::tests::support::test_process::run_in_own_process;
use crate::thread::queue::render_device_state::RenderDeviceState;

fn create_context() -> GpuContext {
  GpuContext::create_headless(RenderBackend::D3d12, checkout_dxc().as_deref()).expect("a Direct3D 12 device")
}

// The removal takes every device of the process on its graphics card.
#[test]
fn waits_for_the_lost_device_until_nothing_holds_it() {
  if create_test_context("to lose").is_none() {
    return;
  }

  run_in_own_process(
    concat!(module_path!(), "::waits_for_the_lost_device_of_its_process"),
    &[],
  );
}

#[test]
#[ignore = "run in its own process by `waits_for_the_lost_device_until_nothing_holds_it`"]
fn waits_for_the_lost_device_of_its_process() {
  let state: RenderDeviceState = RenderDeviceState::default();
  let context: GpuContext = create_context();
  let gpu: RenderGpu = context.gpu;
  let load: wgpu::Buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("held by a load"),
    size: 16,
    usage: wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });

  state.watch_lost_device(&context);
  assert!(
    state.try_forget_lost_device(Instant::now()),
    "a working device is not waited for"
  );

  context.lose();
  state.watch_lost_device(&context);
  assert!(!state.try_forget_lost_device(Instant::now()));
  assert!(
    state.try_forget_lost_device(Instant::now() + LostDevice::WAIT_MOST),
    "a holder that never lets go is not waited for without end"
  );

  state.watch_lost_device(&context);
  drop(context);
  assert!(
    !state.try_forget_lost_device(Instant::now()),
    "the load holds the device"
  );

  drop(load);
  assert!(state.try_forget_lost_device(Instant::now()), "nothing holds the device");
  assert_eq!(
    create_context().gpu,
    gpu,
    "the lost GPU starts again, and none in its place"
  );
}
