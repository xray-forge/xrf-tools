use std::time::Duration;

use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;

#[test]
fn reads_the_newest_frames_that_fit_in_the_span_oldest_first() {
  let mut frame_times: GameFrameTimes = GameFrameTimes::default();

  frame_times.push(&[10.0, 20.0, 30.0]);
  frame_times.push(&[40.0]);

  assert_eq!(frame_times.read(Duration::from_millis(70)), vec![30.0, 40.0]);
  assert_eq!(frame_times.read(Duration::from_millis(69)), vec![40.0]);
  assert_eq!(frame_times.read(Duration::from_millis(30)), Vec::<f32>::new());
  assert_eq!(frame_times.read(Duration::from_secs(1)), vec![10.0, 20.0, 30.0, 40.0]);
}

#[test]
fn lets_the_oldest_frames_go_past_ten_seconds() {
  let mut frame_times: GameFrameTimes = GameFrameTimes::default();

  // Twelve seconds at 100 ms a frame, in quarter-second reports.
  for _ in 0..48 {
    frame_times.push(&[100.0; 3]);
  }

  assert_eq!(frame_times.read(GameFrameTimes::KEPT * 2).len(), 100);

  // A frame longer than the whole history is dropped at once.
  frame_times.push(&[20_000.0]);

  assert!(frame_times.read(GameFrameTimes::KEPT * 3).is_empty());
}

#[test]
fn sums_a_run_of_frames_up_by_its_median_p99_and_worst() {
  // Frames of 1 to 100 ms, out of order.
  let times: Vec<f32> = (1..=100).rev().map(|time| time as f32).collect();
  let summary: GameFrameTimesSummary = GameFrameTimesSummary::of(times).expect("a summary");

  assert_eq!(
    summary,
    GameFrameTimesSummary {
      frames: 100,
      span: 5_050.0,
      median: 50.5,
      p99: 99.0,
      slowest: 100.0,
      worst: 100.0,
    }
  );

  // The median of an odd count is its middle frame.
  assert_eq!(
    GameFrameTimesSummary::of(vec![3.0, 1.0, 2.0]).map(|summary| summary.median),
    Some(2.0)
  );
  assert_eq!(
    GameFrameTimesSummary::of(vec![16.0]),
    Some(GameFrameTimesSummary {
      frames: 1,
      span: 16.0,
      median: 16.0,
      p99: 16.0,
      slowest: 16.0,
      worst: 16.0,
    })
  );
  assert_eq!(GameFrameTimesSummary::of(Vec::new()), None);
}

#[test]
fn says_a_summary_with_its_frame_rate() {
  let summary: GameFrameTimesSummary = GameFrameTimesSummary::of(vec![15.0, 16.0, 17.0, 32.0]).expect("a summary");

  assert_eq!(
    summary.describe(),
    "4 frames over 0.1 s: median 16.5 ms, p99 32.0 ms, worst 32.0 ms (50 fps, 1% low 31)"
  );
}

#[test]
fn takes_the_1_percent_low_from_the_mean_of_the_slowest_hundredth() {
  let mut times: Vec<f32> = vec![10.0; 198];

  times.extend([20.0, 60.0]);

  let summary: GameFrameTimesSummary = GameFrameTimesSummary::of(times).expect("a summary");

  assert_eq!(summary.p99, 10.0);
  assert_eq!(summary.get_low_frame_rate(), 25.0);
}

#[test]
fn drops_what_a_covered_picture_took_once_it_shows() {
  let mut frame_times: GameFrameTimes = GameFrameTimes::default();

  frame_times.push(&[10.0]);
  frame_times.follow_cover(true);
  frame_times.push(&[300.0]);

  assert_eq!(frame_times.read(Duration::from_secs(1)), vec![10.0, 300.0]);

  frame_times.follow_cover(false);
  frame_times.push(&[8.0]);
  frame_times.follow_cover(false);
  frame_times.push(&[9.0]);

  assert_eq!(frame_times.read(Duration::from_secs(1)), vec![8.0, 9.0]);
}

#[test]
fn reads_a_span_of_seconds_up_to_what_is_kept() {
  assert_eq!(GameFrameTimes::check_span(2.5), Some(Duration::from_millis(2_500)));
  assert_eq!(GameFrameTimes::check_span(10.0), Some(Duration::from_secs(10)));
  assert_eq!(GameFrameTimes::check_span(0.0), None);
  assert_eq!(GameFrameTimes::check_span(10.5), None);
  assert_eq!(GameFrameTimes::check_span(f32::NAN), None);
}
