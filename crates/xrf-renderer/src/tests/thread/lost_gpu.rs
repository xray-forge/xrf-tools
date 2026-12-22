use std::sync::Arc;
use std::time::Instant;

use xrf_renderer_contract::{RenderCapture, RenderLevelHit};

use crate::tests::support::test_context::create_test_context;
use crate::tests::thread::fixtures::{HELPER, START, WAIT, capture, open_viewport, pick};
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_queue::RenderQueue;

/// A GPU lost while a level is drawn is started again and the level streamed onto it anew, drawn as it was.
#[test]
fn draws_the_level_again_after_the_gpu_is_lost() {
  if create_test_context("to lose").is_none() {
    return;
  }

  let queue: RenderQueue = open_viewport(Arc::default());
  let drawn: RenderCapture = capture(&queue, START).expect("a frame captured");

  queue.send(RenderCommand::LoseGpu);

  let lost: Instant = Instant::now();
  // A frame caught by the loss answers with an error.
  let again: RenderCapture = loop {
    match capture(&queue, START) {
      Ok(capture) => break capture,
      Err(error) => assert!(lost.elapsed() < START, "still not drawn: {error}"),
    }
  };

  assert_eq!((again.width, again.height), (drawn.width, drawn.height));
  assert!(
    matches!(pick(&queue), Some(RenderLevelHit::Helper { object: HELPER, .. })),
    "the level's helper stands again"
  );

  queue.stop(WAIT);
}
