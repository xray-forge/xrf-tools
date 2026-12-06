use std::time::Duration;

use crate::console::commands::game_render_commands::GameRenderCommands;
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

  // Twelve seconds at 100 ms a frame, in reports of a quarter second.
  for _ in 0..48 {
    frame_times.push(&[100.0; 3]);
  }

  assert_eq!(frame_times.read(GameFrameTimes::KEPT * 2).len(), 100);

  // A frame longer than all that is kept goes at once.
  frame_times.push(&[20_000.0]);

  assert!(frame_times.read(GameFrameTimes::KEPT * 3).is_empty());
}

#[test]
fn sums_a_run_of_frames_up_by_its_median_p99_and_worst() {
  // A hundred frames: 1 to 100 ms, given out of order.
  let times: Vec<f32> = (1..=100).rev().map(|time| time as f32).collect();
  let summary: GameFrameTimesSummary = GameFrameTimesSummary::of(times).expect("a summary");

  assert_eq!(
    summary,
    GameFrameTimesSummary {
      frames: 100,
      span: 5_050.0,
      median: 50.5,
      p99: 99.0,
      worst: 100.0,
    }
  );

  // An odd count's median is its middle frame; one frame is its own every figure.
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
    "4 frames over 0.1 s: median 16.5 ms, p99 32.0 ms, worst 32.0 ms (50 fps)"
  );
}

#[test]
fn reads_a_span_of_seconds_up_to_what_is_kept() {
  assert_eq!(GameRenderCommands::read_span(None), Some(Duration::from_secs(5)));
  assert_eq!(GameRenderCommands::read_span(Some(" ")), Some(Duration::from_secs(5)));
  assert_eq!(
    GameRenderCommands::read_span(Some("2.5")),
    Some(Duration::from_millis(2_500))
  );
  assert_eq!(GameRenderCommands::read_span(Some("10")), Some(Duration::from_secs(10)));
  assert_eq!(GameRenderCommands::read_span(Some("0")), None);
  assert_eq!(GameRenderCommands::read_span(Some("10.5")), None);
  assert_eq!(GameRenderCommands::read_span(Some("five")), None);
}
