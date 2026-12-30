use std::time::{Duration, Instant};

use crate::frame::timing::pacing::just_in_time_pacer::JustInTimePacer;
use crate::frame::timing::pacing::submitted_frame_time::SubmittedFrameTime;
use crate::tests::support::test_context::create_test_context;

const fn ms(time: u64) -> Duration {
  Duration::from_millis(time)
}

// The next frame is ready as the GPU ends the last one: a GPU time after that one began, less the next one's own work.
#[test]
fn starts_a_frame_its_own_work_ahead_of_the_gpu_ending_the_last_one() {
  let submitted: Instant = Instant::now();
  let ended: Instant = submitted + ms(4);

  assert_eq!(
    JustInTimePacer::get_start(submitted, Some(ended), ms(8), ms(3)),
    ended + ms(5),
    "the last frame began once the one before it was done"
  );
  assert_eq!(
    JustInTimePacer::get_start(submitted, None, ms(8), ms(3)),
    submitted + ms(5),
    "the last frame began as it was submitted, the GPU having been idle"
  );
}

// A processor slower than the GPU is never held.
#[test]
fn starts_at_once_where_the_frames_own_work_outlasts_the_gpus() {
  let submitted: Instant = Instant::now();

  assert!(JustInTimePacer::get_start(submitted, None, ms(3), ms(8)) <= submitted);
}

// The wait is told from its length: the frames here end at once, so the last one counts from its submission.
#[test]
fn holds_a_frame_by_the_shortest_of_the_latest_gpu_times_once_two_were_presented() {
  let Some(context) = create_test_context("to start frames just in time") else {
    return;
  };
  let submit = |at: Instant| SubmittedFrameTime {
    index: context.queue.submit([]).unwrap(),
    at,
    took: ms(20),
  };
  let mut pacer: JustInTimePacer = JustInTimePacer::default();
  let wait = |pacer: &mut JustInTimePacer| -> Duration {
    let waiting: Instant = Instant::now();

    pacer.wait_for_start(&context.device, ms(30));

    waiting.elapsed()
  };

  // A short time long past is not expected again. The others are far longer, so a wait a busy machine stretches is not
  // taken for theirs.
  for gpu in [10, 900, 900, 900, 900, 250, 900, 900, 900] {
    pacer.note_gpu_time(ms(gpu));
  }

  assert!(wait(&mut pacer) < ms(100), "no frame was presented");

  pacer.note_submitted(submit(Instant::now()));

  assert!(wait(&mut pacer) < ms(100), "one frame was presented");

  let submitted: Instant = Instant::now();

  pacer.note_submitted(submit(submitted));
  wait(&mut pacer);

  let started: Duration = submitted.elapsed();

  assert!(
    (ms(200)..ms(800)).contains(&started),
    "250 ms of the GPU less 30 of the frame's work and 20 of its submission, not {started:?}"
  );

  pacer.release();
  pacer.note_submitted(submit(Instant::now()));

  assert!(
    wait(&mut pacer) < ms(100),
    "a frame that presented nothing came between"
  );
}
