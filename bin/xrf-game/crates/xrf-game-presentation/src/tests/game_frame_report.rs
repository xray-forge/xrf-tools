use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};
use std::task::Waker;

use xrf_renderer_contract::{RenderEventSink, RenderFrameReport, RenderSettleReport, RenderViewportEvent};

use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_render_sink::GameRenderSink;

/// Creates a renderer frame report with `cpu_time` milliseconds of render thread work per frame.
fn report(cpu_time: f32) -> Box<RenderFrameReport> {
  Box::new(RenderFrameReport {
    cpu_time,
    frame_times: vec![16.0],
    ..RenderFrameReport::default()
  })
}

#[test]
fn lends_the_latest_frame_report_to_every_reader_until_the_next() {
  let frame: Arc<Mutex<Option<Arc<RenderFrameReport>>>> = Arc::new(Mutex::new(None));
  let sink: GameRenderSink = GameRenderSink {
    scene: Arc::new(AtomicU64::new(GameRenderSink::NO_SCENE)),
    ready: Arc::new(AtomicBool::new(false)),
    load: Arc::new(Mutex::new(None)),
    settle: Arc::new(Mutex::new(RenderSettleReport::default())),
    drawn: Arc::new(AtomicU64::new(0)),
    frame: Arc::clone(&frame),
    frame_times: Arc::new(Mutex::new(GameFrameTimes::default())),
    waker: Waker::noop().clone(),
  };
  let read = || frame.lock().expect("the report").clone();

  sink.send(RenderViewportEvent::Frame { report: report(4.0) });

  let first: Option<Arc<RenderFrameReport>> = read();
  let second: Option<Arc<RenderFrameReport>> = read();

  assert_eq!(first.as_ref().map(|report| report.cpu_time), Some(4.0));
  assert!(
    first
      .zip(second)
      .is_some_and(|(first, second)| Arc::ptr_eq(&first, &second)),
    "a reader takes the report, another reads the same one after it"
  );

  sink.send(RenderViewportEvent::Frame { report: report(5.0) });

  assert_eq!(read().map(|report| report.cpu_time), Some(5.0), "the next replaces it");
}

// Only the shown scene's settle counts: a report of a scene hidden since tells nothing of the level shown.
#[test]
fn keeps_how_far_the_shown_scene_settled_alone() {
  let settle: Arc<Mutex<RenderSettleReport>> = Arc::new(Mutex::new(RenderSettleReport::default()));
  let sink: GameRenderSink = GameRenderSink {
    scene: Arc::new(AtomicU64::new(7)),
    ready: Arc::new(AtomicBool::new(false)),
    load: Arc::new(Mutex::new(None)),
    settle: Arc::clone(&settle),
    drawn: Arc::new(AtomicU64::new(0)),
    frame: Arc::new(Mutex::new(None)),
    frame_times: Arc::new(Mutex::new(GameFrameTimes::default())),
    waker: Waker::noop().clone(),
  };
  let report = |scene: u32, settled: u64| RenderSettleReport {
    scene,
    settled,
    is_hidden: false,
  };

  sink.send(RenderViewportEvent::Settle { report: report(7, 3) });
  sink.send(RenderViewportEvent::Settle { report: report(6, 1) });

  assert_eq!(*settle.lock().expect("the settle"), report(7, 3));
}
