use std::time::{Duration, Instant};

use xrf_testing::TestSkip;

use crate::context::gpu_context::GpuContext;
use crate::frame::timing::pacing::present_timer::PresentTimer;
use crate::tests::support::test_context::{create_own_test_context, create_test_context};
use crate::tests::support::test_process::{VALIDATION, run_in_own_process};

fn finish_work(context: &GpuContext) {
  let encoder: wgpu::CommandEncoder = context
    .device
    .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

  context.queue.submit([encoder.finish()]);
  context
    .device
    .poll(wgpu::PollType::wait_indefinitely())
    .expect("the queue runs on");
}

#[test]
fn a_held_queue_runs_on_at_its_time_and_after_the_timer_is_dropped() {
  let Some(context) = create_test_context("to hold presents on") else {
    return;
  };

  {
    let mut timer: PresentTimer = PresentTimer::default();
    let at: Instant = Instant::now() + Duration::from_millis(60);

    let is_held: bool = timer.hold(&context.queue, at);

    finish_work(&context);
    assert_eq!(is_held, context.adapter.get_info().backend == wgpu::Backend::Dx12);

    if is_held {
      assert!(Instant::now() >= at, "the queue ran before its time");
    }

    timer.hold(&context.queue, Instant::now() + Duration::from_millis(20));
  }

  finish_work(&context);
}

// The tests' shared device would keep Direct3D 12 loaded, so the timer gets a process of its own.
#[test]
fn a_timer_is_dropped_after_the_gpu_it_held() {
  let Some(context) = create_test_context("to hold presents on") else {
    return;
  };

  if context.adapter.get_info().backend != wgpu::Backend::Dx12 {
    return TestSkip::report("no D3D12 to hold presents on");
  }

  run_in_own_process(
    concat!(module_path!(), "::a_timer_is_dropped_after_the_only_gpu_of_its_process"),
    &VALIDATION,
  );
}

#[test]
#[ignore = "run in its own process by `a_timer_is_dropped_after_the_gpu_it_held`"]
fn a_timer_is_dropped_after_the_only_gpu_of_its_process() {
  let context: GpuContext = create_own_test_context("to hold presents on").expect("the GPU the parent test found");
  let mut timer: PresentTimer = PresentTimer::default();

  // The hold is still pending as the GPU goes, and the timer follows at the end of the test.
  assert!(timer.hold(&context.queue, Instant::now() + Duration::from_millis(60)));

  drop(context);
}
