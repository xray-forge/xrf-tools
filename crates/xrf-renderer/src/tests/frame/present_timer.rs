use std::time::{Duration, Instant};

use crate::context::gpu_context::GpuContext;
use crate::frame::timing::pacing::present_timer::PresentTimer;
use crate::tests::support::test_context::create_test_context;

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
