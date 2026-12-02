use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use crate::capture::sequence::sequence_event::SequenceEvent;
use crate::capture::sequence::sequence_job::SequenceJob;
use crate::contract::capture::render_sequence_capture::RenderSequenceCapture;

const SEQUENCE: RenderSequenceCapture = RenderSequenceCapture {
  at: 600.0,
  step: 0.25,
  warm_up_frames: 2,
  frames: 3,
  temporal_samples: None,
};

fn start(sequence: RenderSequenceCapture) -> (SequenceJob, Receiver<SequenceEvent>) {
  let (events, receiver) = channel();

  (
    SequenceJob::new(sequence, events).expect("the sequence is valid"),
    receiver,
  )
}

#[test]
fn refuses_a_sequence_that_reads_nothing_back_or_steps_by_no_time() {
  for sequence in [
    RenderSequenceCapture { frames: 0, ..SEQUENCE },
    RenderSequenceCapture {
      frames: SequenceJob::MOST_FRAMES + 1,
      ..SEQUENCE
    },
    RenderSequenceCapture { step: 0.0, ..SEQUENCE },
    RenderSequenceCapture { at: -1.0, ..SEQUENCE },
    RenderSequenceCapture {
      temporal_samples: Some(0),
      ..SEQUENCE
    },
  ] {
    assert!(SequenceJob::new(sequence, channel().0).is_err(), "{sequence:?}");
  }
}

#[test]
fn refuses_a_sequence_drawn_past_the_latest_time() {
  for sequence in [
    RenderSequenceCapture { at: 1e20, ..SEQUENCE },
    RenderSequenceCapture { step: 1e17, ..SEQUENCE },
    RenderSequenceCapture {
      at: f64::MAX,
      step: f32::MAX,
      ..SEQUENCE
    },
  ] {
    assert!(SequenceJob::new(sequence, channel().0).is_err(), "{sequence:?}");
  }

  assert!(
    SequenceJob::new(
      RenderSequenceCapture {
        at: SequenceJob::LATEST_SECONDS - 10.0,
        step: 1.0,
        ..SEQUENCE
      },
      channel().0
    )
    .is_ok()
  );
}

// Its warm-up restarts the view and reads nothing back; each frame after is a step on, whatever it took to draw.
#[test]
fn draws_its_lead_in_then_its_frames_a_step_apart() {
  let (mut job, _events) = start(SEQUENCE);

  assert!(job.is_starting());
  assert_eq!(job.get_time(), Some(Duration::from_secs(600)));
  assert_eq!(job.get_kept_frame(), None);

  job.advance(None);

  assert!(!job.is_starting());
  assert_eq!(job.get_time(), Some(Duration::from_secs_f64(600.25)));

  job.advance(None);

  assert_eq!(job.get_kept_frame(), Some((0, None, 600.5)));
  assert_eq!(job.get_reference(), None);
}

#[test]
fn keeps_its_time_to_the_millisecond_hours_into_a_level() {
  let (job, _events) = start(RenderSequenceCapture {
    at: 40_000.001,
    warm_up_frames: 0,
    ..SEQUENCE
  });
  let Some((_, _, time)) = job.get_kept_frame() else {
    panic!("its first frame is read back");
  };

  assert!((time - 40_000.001).abs() < 1e-6, "{time}");
}

// A frame read back but never copied out ends it: the frames after would no longer follow one another.
#[test]
fn stops_when_a_frame_read_back_was_not_copied() {
  let (mut job, events) = start(RenderSequenceCapture {
    warm_up_frames: 0,
    ..SEQUENCE
  });

  job.advance(None);

  assert!(job.is_ended());
  assert!(matches!(events.try_recv(), Ok(SequenceEvent::Stopped { .. })));
}

// A reference draws each frame at every sample, its time held over them; its warm-up at its first sample alone.
#[test]
fn a_reference_holds_its_time_over_a_frames_samples() {
  let (mut job, _events) = start(RenderSequenceCapture {
    warm_up_frames: 1,
    temporal_samples: Some(4),
    ..SEQUENCE
  });

  assert_eq!(job.get_reference(), Some((0, 4)));

  job.advance(None);

  assert_eq!(job.get_reference(), Some((0, 4)));
  assert_eq!(job.get_kept_frame(), Some((0, Some(0), 600.25)));
  assert!(job.is_drawing());
}
