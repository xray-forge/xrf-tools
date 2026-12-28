use std::time::Duration;

use xrf_renderer_contract::{RenderFrameHitch, RenderFrameRate, RenderHitchCause};

use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::hitch::hitch_detector::HitchDetector;
use crate::frame::timing::presented_frame::PresentedFrame;
use crate::frame::timing::span::frame_span::FrameSpan;

/// Frame of a test, in whole milliseconds. Its GPU time is read back with the next frame.
#[derive(Clone, Copy)]
struct Timed {
  interval: u64,
  image_wait: u64,
  cpu: u64,
  gpu: Option<f32>,
  limit: Option<u32>,
}

const USUAL: Timed = Timed {
  interval: 10,
  image_wait: 5,
  cpu: 2,
  gpu: Some(9.0),
  limit: None,
};

fn detect(frames: impl IntoIterator<Item = Timed>) -> Vec<RenderFrameHitch> {
  let mut detector: HitchDetector = HitchDetector::default();
  let mut found: Vec<RenderFrameHitch> = Vec::new();
  let mut spans: Vec<FrameSpan> = Vec::new();

  for (tag, frame) in (0..).zip(frames) {
    detector.record(
      Duration::from_millis(frame.interval),
      &PresentedFrame {
        tag,
        frame_rate: RenderFrameRate {
          limit: frame.limit,
          ..RenderFrameRate::default()
        },
        cpu: Duration::from_millis(frame.cpu),
        phases: FramePhases {
          acquire: Duration::from_millis(frame.image_wait),
          ..FramePhases::default()
        },
        spans: &spans,
        groups: &[],
      },
      &mut found,
    );
    spans = frame
      .gpu
      .map(|gpu| FrameSpan {
        tag,
        gpu,
        render_latency: None,
      })
      .into_iter()
      .collect();
  }

  found
}

fn detect_after_usual(frames: &[Timed]) -> Vec<RenderFrameHitch> {
  let usual = std::iter::repeat_n(USUAL, HitchDetector::WARM_UP);
  let after = std::iter::repeat_n(USUAL, HitchDetector::PATIENCE as usize);

  detect(usual.chain(frames.iter().copied()).chain(after))
}

#[test]
fn finds_a_late_image_while_the_gpu_is_as_usual() {
  let found: Vec<RenderFrameHitch> = detect_after_usual(&[Timed {
    interval: 27,
    image_wait: 22,
    ..USUAL
  }]);

  assert_eq!(
    found,
    [RenderFrameHitch {
      cause: RenderHitchCause::Swapchain,
      frame_time: 27.0,
      usual_frame_time: 10.0,
      image_wait: 22.0,
      cpu_time: 2.0,
      gpu_time: Some(9.0),
    }]
  );
}

#[test]
fn blames_the_gpu_for_the_wait_some_frames_after_its_long_one() {
  let long: Timed = Timed {
    gpu: Some(26.0),
    ..USUAL
  };
  let waiting: Timed = Timed {
    interval: 27,
    image_wait: 22,
    ..USUAL
  };

  for between in [1, 2] {
    let mut frames: Vec<Timed> = vec![USUAL; between + 2];

    frames[0] = long;
    frames[between + 1] = waiting;

    let found: Vec<RenderFrameHitch> = detect_after_usual(&frames);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].cause, RenderHitchCause::Gpu, "{between} frames between");
    assert_eq!(found[0].gpu_time, Some(26.0));
  }
}

#[test]
fn tells_render_thread_work_from_time_spent_on_neither() {
  let found: Vec<RenderFrameHitch> = detect_after_usual(&[
    Timed {
      interval: 25,
      cpu: 18,
      ..USUAL
    },
    USUAL,
    Timed { interval: 25, ..USUAL },
  ]);

  assert_eq!(
    found.iter().map(|hitch| hitch.cause).collect::<Vec<_>>(),
    [RenderHitchCause::RenderThread, RenderHitchCause::Other]
  );
}

#[test]
fn reports_without_a_gpu_time_when_none_is_read_back() {
  let untimed: Timed = Timed { gpu: None, ..USUAL };
  let slow: Timed = Timed {
    interval: 27,
    image_wait: 22,
    ..untimed
  };
  let usual = std::iter::repeat_n(untimed, HitchDetector::WARM_UP);
  let after = std::iter::repeat_n(untimed, HitchDetector::PATIENCE as usize);

  assert!(detect(usual.clone().chain([slow]).chain(after.clone().take(1))).is_empty());

  let found: Vec<RenderFrameHitch> = detect(usual.chain([slow]).chain(after));

  assert_eq!(found.len(), 1);
  assert_eq!(found[0].cause, RenderHitchCause::Swapchain);
  assert_eq!(found[0].gpu_time, None);
}

#[test]
fn ignores_small_changes_and_a_new_steady_rate() {
  let slower: Timed = Timed { interval: 13, ..USUAL };

  assert!(detect_after_usual(&[slower]).is_empty());

  let found: Vec<RenderFrameHitch> = detect_after_usual(&[Timed { interval: 33, ..USUAL }; 300]);

  assert!(found.len() < 130, "{} slow frames of 300 at a new rate", found.len());
}

#[test]
fn starts_over_at_a_new_limit() {
  let limited: Timed = Timed {
    interval: 33,
    limit: Some(30),
    ..USUAL
  };

  assert!(detect_after_usual(&[limited; 60]).is_empty());
}

#[test]
fn waits_for_usual_times_before_it_finds_any() {
  let slow: Timed = Timed { interval: 90, ..USUAL };

  assert!(detect(std::iter::repeat_n(USUAL, HitchDetector::WARM_UP - 1).chain([slow, USUAL, USUAL])).is_empty());
}
