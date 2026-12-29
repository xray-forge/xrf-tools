use std::time::{Duration, Instant};

use xrf_renderer_core::{StagingLane, UploadContext};
use xrf_streaming::LoadWorkers;

use crate::scene::level::load::level_staging_trim::LevelStagingTrim;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_workers::create_workers;

/// Leaves `size` bytes of staging buffers idle, as a finished load does.
fn leave_idle(uploads: &UploadContext, queue: &wgpu::Queue, size: usize) {
  let bytes: Vec<u8> = vec![0; size];
  let encoder: wgpu::CommandEncoder = uploads.get_device().create_command_encoder(&Default::default());

  for page in uploads
    .stage_lanes("load", &[StagingLane::new(&bytes)])
    .expect("the pages are staged")
    .pages
  {
    page.recall(&encoder);
  }

  queue.submit([encoder.finish()]);
  uploads
    .get_device()
    .poll(wgpu::PollType::wait_indefinitely())
    .expect("the copies finish");
}

// A cut settling before the buffers are freed would lift a host's cover over the stall.
#[test]
fn is_done_only_after_the_first_frames_and_with_the_idle_buffers_freed() {
  let Some(context) = create_test_context("to free staging buffers of") else {
    return;
  };
  let uploads: UploadContext = UploadContext::new(&context.device);
  let workers: LoadWorkers = create_workers();
  let mut trim: LevelStagingTrim = LevelStagingTrim::default();

  leave_idle(&uploads, &context.queue, 96 * 1024 * 1024);

  assert!(uploads.is_trimmable());
  assert!(!trim.is_done(), "the level is not ready yet");

  trim.advance(&workers, &uploads);

  assert!(uploads.is_trimmable(), "the first frame drawn waits for nothing freed");
  assert!(!trim.is_done());

  let started: Instant = Instant::now();

  while !trim.is_done() && started.elapsed() < Duration::from_secs(10) {
    trim.advance(&workers, &uploads);
    std::thread::yield_now();
  }

  assert!(trim.is_done());
  assert!(!uploads.is_trimmable());
}
