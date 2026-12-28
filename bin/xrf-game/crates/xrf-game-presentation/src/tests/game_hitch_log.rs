use std::time::{Duration, Instant};

use xrf_renderer_contract::{RenderFrameHitch, RenderHitchCause};

use crate::render::game_hitch_counts::GameHitchCounts;
use crate::render::game_hitch_log::GameHitchLog;

const LATE_IMAGE: RenderFrameHitch = RenderFrameHitch {
  cause: RenderHitchCause::Swapchain,
  frame_time: 27.31,
  usual_frame_time: 16.7,
  image_wait: 18.9,
  cpu_time: 2.1,
  gpu_time: Some(8.4),
};

const LONG_GPU: RenderFrameHitch = RenderFrameHitch {
  cause: RenderHitchCause::Gpu,
  frame_time: 24.0,
  gpu_time: None,
  ..LATE_IMAGE
};

#[test]
fn counts_without_a_line_until_enabled() {
  let mut log: GameHitchLog = GameHitchLog::default();

  assert_eq!(log.record(&[LATE_IMAGE, LONG_GPU, LATE_IMAGE], Instant::now()), None);
  assert_eq!(
    log.get_counts(),
    GameHitchCounts {
      gpu_count: 1,
      swapchain_count: 2,
      ..GameHitchCounts::default()
    }
  );
}

#[test]
fn writes_one_line_an_interval_about_the_slowest() {
  let start: Instant = Instant::now();
  let mut log: GameHitchLog = GameHitchLog::default();

  log.enable();

  assert_eq!(
    log.record(&[LONG_GPU, LATE_IMAGE], start).as_deref(),
    Some(
      "Slow frame 27.3 ms (usually 16.7), held by a late screen image: image wait 18.9, GPU 8.4, render thread 2.1; \
       1 more since the last line"
    )
  );
  assert_eq!(
    log.record(&[LONG_GPU, LONG_GPU], start + Duration::from_millis(900)),
    None
  );

  log.set_background(true);

  assert_eq!(
    log.record(&[LONG_GPU], start + GameHitchLog::INTERVAL).as_deref(),
    Some(
      "Slow frame 24.0 ms (usually 16.7), held by the GPU: image wait 18.9, GPU not timed, render thread 2.1; in the \
       background; 2 more since the last line"
    )
  );
  assert_eq!(log.get_counts().gpu_count, 4);
}
