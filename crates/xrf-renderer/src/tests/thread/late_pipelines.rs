use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderCapture, RenderCaptureCopy, RenderFrameReport, RenderLevelHit, RenderScreenshot};

use crate::capture::record::record_event::RecordEvent;
use crate::tests::support::test_context::create_test_context;
use crate::tests::thread::fixtures::{HELPER, SIZE, START, VIEWPORT, WAIT, capture, lay_out, open_viewport, pick};
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_queue::RenderQueue;

/// Reads the viewport's next frame back drawn apart, its helpers over it.
fn screenshot(queue: &RenderQueue, wait: Duration) -> RenderCapture {
  let (reply, answer): (Sender<XrfResult<RenderCaptureCopy>>, Receiver<_>) = channel();

  queue.send(RenderCommand::Screenshot {
    id: VIEWPORT,
    screenshot: RenderScreenshot { is_helped: true },
    reply,
  });

  answer
    .recv_timeout(wait)
    .expect("an answer")
    .and_then(RenderCaptureCopy::read)
    .expect("a frame captured")
}

/// The viewport's report of its frames up to now: the first made after the ask.
fn describe_frame(queue: &RenderQueue) -> RenderFrameReport {
  let ask = || -> Option<RenderFrameReport> {
    let (reply, answer): (Sender<Option<RenderFrameReport>>, Receiver<_>) = channel();

    queue.send(RenderCommand::DescribeFrame { id: VIEWPORT, reply });

    answer.recv_timeout(WAIT).expect("an answer")
  };
  let before: Option<RenderFrameReport> = ask();
  let asked: Instant = Instant::now();

  while asked.elapsed() < WAIT {
    match ask() {
      Some(report) if before.as_ref() != Some(&report) => return report,
      _ => std::thread::sleep(Duration::from_millis(10)),
    }
  }

  panic!("No frame was reported");
}

// A pipeline made once frames are drawn stalls the frame that first asks for it.
#[test]
fn makes_no_pipeline_once_its_first_frame_is_drawn() {
  if create_test_context("to draw frames on").is_none() {
    return;
  }

  let is_cut: Arc<AtomicBool> = Arc::default();
  let queue: RenderQueue = open_viewport(Arc::clone(&is_cut));
  let shown: RenderCapture = capture(&queue, START).expect("a frame captured");

  assert_eq!((shown.width, shown.height), SIZE);
  assert!(
    matches!(pick(&queue), Some(RenderLevelHit::Helper { object: HELPER, .. })),
    "the helper stands over the sector"
  );

  let shot: RenderCapture = screenshot(&queue, WAIT);

  assert_eq!((shot.width, shot.height), SIZE);
  assert!(
    shot.pixels.as_chunks::<4>().0.iter().all(|texel| texel[3] == u8::MAX),
    "a screenshot reads opaque as copied, its helpers composited over the frame"
  );

  is_cut.store(true, Ordering::Release);
  capture(&queue, WAIT).expect("a frame captured");

  lay_out(&queue, SIZE.0 / 2);
  assert_eq!(capture(&queue, WAIT).expect("a frame captured").width, SIZE.0 / 2);

  let (events, recorded): (Sender<RecordEvent>, Receiver<RecordEvent>) = channel();

  queue.send(RenderCommand::Record {
    id: VIEWPORT,
    size: (SIZE.0 / 4, SIZE.1 / 2),
    events,
  });

  assert!(matches!(recorded.recv_timeout(WAIT), Ok(RecordEvent::Frame(_))));

  drop(recorded);

  assert_eq!(describe_frame(&queue).late_pipelines, 0);

  queue.stop(WAIT);
}
