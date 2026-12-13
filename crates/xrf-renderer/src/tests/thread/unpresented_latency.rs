use std::time::Duration;

use crate::context::gpu_context::GpuContext;
use crate::tests::support::test_context::create_test_context;
use crate::thread::gpu::unpresented_latency::UnpresentedLatency;

/// Submits an empty frame, answering its submission.
fn submit(context: &GpuContext) -> wgpu::SubmissionIndex {
  let encoder: wgpu::CommandEncoder = context
    .device
    .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

  context
    .queue
    .submit([encoder.finish()])
    .expect("a submission answers its index")
}

/// Whether the GPU finished `submitted`, asked without waiting.
fn is_done(context: &GpuContext, submitted: wgpu::SubmissionIndex) -> bool {
  context
    .device
    .poll(wgpu::PollType::Wait {
      submission_index: Some(submitted),
      timeout: Some(Duration::ZERO),
    })
    .is_ok()
}

#[test]
fn waits_after_each_frame_presenting_nothing_for_the_one_before_until_a_frame_presents() {
  let Some(context) = create_test_context("to submit frames to") else {
    return;
  };
  let mut latency: UnpresentedLatency = UnpresentedLatency::default();
  let first: wgpu::SubmissionIndex = submit(&context);

  assert_eq!(
    latency.hold(&context.device, first.clone()),
    Duration::ZERO,
    "the first has none before it"
  );

  let second: wgpu::SubmissionIndex = submit(&context);

  latency.hold(&context.device, second);

  assert!(is_done(&context, first), "the one before is done once held");

  latency.release();

  assert_eq!(
    latency.hold(&context.device, submit(&context)),
    Duration::ZERO,
    "a frame presented in between leaves none to wait for"
  );
}
