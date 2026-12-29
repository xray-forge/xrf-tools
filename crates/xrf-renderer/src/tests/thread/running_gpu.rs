use std::time::Instant;

use xrf_env_flags::EnvFlags;

use crate::context::gpu_context::GpuContext;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::{create_own_test_context, create_test_context};
use crate::tests::support::test_workers::create_workers;
use crate::tests::thread::fixtures::run_in_own_process;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::gpu::starting_gpu::StartingGpu;

// Releasing the only GPU of a process unloads Direct3D 12, and a hold's fence released after that crashes. The tests'
// shared device and the validation layer both keep it loaded, so the release gets a process without either.
#[test]
fn releases_the_gpu_after_a_present_was_held() {
  if create_test_context("to release").is_none() {
    return;
  }

  run_in_own_process(
    concat!(module_path!(), "::releases_the_only_gpu_of_its_process"),
    &[EnvFlags::WGPU_VALIDATION],
  );
}

#[test]
#[ignore = "run in its own process by `releases_the_gpu_after_a_present_was_held`"]
fn releases_the_only_gpu_of_its_process() {
  let context: GpuContext = create_own_test_context("to release").expect("the GPU the parent test found");
  let is_dx12: bool = context.adapter.get_info().backend == wgpu::Backend::Dx12;
  let starting: StartingGpu =
    StartingGpu::begin(context, &ShaderLibrary::default(), &create_workers(), None).expect("the pass thread");
  let mut running: RunningGpu = match starting.finish() {
    Ok(running) => running,
    Err(error) => panic!("The passes cannot be built: {error}"),
  };

  assert_eq!(
    running.present_timer.hold(&running.gpu.context.queue, Instant::now()),
    is_dx12
  );

  running.release();
}
