use std::time::{Duration, Instant};

use xrf_renderer_contract::RenderFrameRate;
use xrf_renderer_core::ExecutedGroup;

use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::frame_statistics::FrameStatistics;
use crate::frame::timing::presented_frame::PresentedFrame;
use crate::frame::timing::span::frame_span::FrameSpan;

#[test]
fn reports_only_once_due_and_drawn() {
  let start: Instant = Instant::now();
  let mut statistics: FrameStatistics = FrameStatistics::new(start);

  assert!(statistics.take(start + Duration::from_secs(1)).is_none());

  let phases = |prepare: u64, present: u64| FramePhases {
    prepare: Duration::from_millis(prepare),
    present: Duration::from_millis(present),
    ..FramePhases::default()
  };

  let groups = |record: u64, finish: u64| {
    [ExecutedGroup {
      name: "scene",
      record: Duration::from_millis(record),
      finish: Duration::from_millis(finish),
    }]
  };

  statistics.record(
    Duration::from_millis(10),
    &PresentedFrame {
      tag: 1,
      frame_rate: RenderFrameRate::default(),
      cpu: Duration::from_millis(1),
      phases: phases(2, 4),
      spans: &[FrameSpan {
        tag: 0,
        gpu: 4.0,
        render_latency: Some(9.0),
      }],
      groups: &groups(1, 2),
    },
  );
  statistics.record(
    Duration::from_millis(30),
    &PresentedFrame {
      tag: 2,
      frame_rate: RenderFrameRate::default(),
      cpu: Duration::from_millis(3),
      phases: phases(4, 8),
      spans: &[],
      groups: &groups(3, 4),
    },
  );

  assert!(statistics.take(start + Duration::from_millis(100)).is_none());

  let summary = statistics.take(start + Duration::from_millis(500)).unwrap();

  assert!((summary.frames_per_second - 4.0).abs() < 1e-3);
  assert!((summary.frame_time - 20.0).abs() < 1e-3);
  assert!((summary.frame_time_max - 30.0).abs() < 1e-3);
  assert_eq!(summary.frame_times, vec![10.0, 30.0]);
  assert!((summary.cpu_time - 2.0).abs() < 1e-3);
  assert_eq!(summary.cpu_times, vec![1.0, 3.0]);
  // A frame without its GPU time is not counted.
  assert_eq!(summary.gpu_time, Some(4.0));
  assert_eq!(summary.gpu_times, vec![4.0]);
  // Nor is its render latency.
  assert_eq!(summary.render_latency, Some(9.0));
  // Each group is averaged over the frames, by name.
  assert_eq!(summary.groups.len(), 1);
  assert!((summary.groups[0].record - 2.0).abs() < 1e-3);
  assert!((summary.groups[0].finish - 3.0).abs() < 1e-3);
  // Each phase is averaged over the frames separately.
  assert!((summary.phases.prepare - 3.0).abs() < 1e-3);
  assert!((summary.phases.present - 6.0).abs() < 1e-3);
  assert_eq!(summary.phases.acquire, 0.0);
}

#[test]
fn starts_over_when_the_picture_shows_again() {
  let start: Instant = Instant::now();
  let mut statistics: FrameStatistics = FrameStatistics::new(start);
  let record = |statistics: &mut FrameStatistics, is_covered: bool, at: u64, interval: u64| {
    statistics.follow_cover(is_covered, start + Duration::from_millis(at));
    statistics.record(
      Duration::from_millis(interval),
      &PresentedFrame {
        tag: at,
        frame_rate: RenderFrameRate::default(),
        cpu: Duration::from_millis(1),
        phases: FramePhases::default(),
        spans: &[],
        groups: &[],
      },
    );
  };

  record(&mut statistics, true, 0, 300);

  let covered = statistics
    .take(start + Duration::from_millis(300))
    .expect("a covered report");

  assert!(covered.is_covered);

  record(&mut statistics, true, 400, 100);
  record(&mut statistics, false, 410, 10);

  let shown = statistics
    .take(start + Duration::from_millis(700))
    .expect("a shown report");

  assert!(!shown.is_covered);
  assert_eq!(shown.frame_times, [10.0]);
}

#[test]
fn finds_a_slow_frame_across_reports() {
  let start: Instant = Instant::now();
  let mut statistics: FrameStatistics = FrameStatistics::new(start);
  let record = |statistics: &mut FrameStatistics, tag: u64, interval: u64| {
    statistics.record(
      Duration::from_millis(interval),
      &PresentedFrame {
        tag,
        frame_rate: RenderFrameRate::default(),
        cpu: Duration::from_millis(1),
        phases: FramePhases::default(),
        spans: &[],
        groups: &[],
      },
    );
  };

  for tag in 0..40 {
    record(&mut statistics, tag, 10);
  }

  let first = statistics
    .take(start + Duration::from_millis(400))
    .expect("the first report");

  assert!(first.hitches.is_empty());

  record(&mut statistics, 40, 30);

  for tag in 41..50 {
    record(&mut statistics, tag, 10);
  }

  let second = statistics
    .take(start + Duration::from_millis(800))
    .expect("the second report");

  assert_eq!(second.hitches.len(), 1);
  assert_eq!(second.hitches[0].frame_time, 30.0);
}
