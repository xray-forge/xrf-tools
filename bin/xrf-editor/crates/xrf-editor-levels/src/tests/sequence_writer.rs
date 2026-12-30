use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};

use xrf_error::XrfError;
use xrf_image::{ImageFileReader, RgbaImage};
use xrf_renderer::{SequenceEvent, SequenceGBufferFlags};
use xrf_renderer_contract::{RenderCapture, RenderCaptureCopy, RenderSequenceCapture};
use xrf_testing::GeneratedResources;

use crate::viewer::LevelViewerDirectory;
#[cfg(windows)]
use crate::viewer::recording::writer::MediaProbe;
#[cfg(windows)]
use crate::viewer::sequence::SequenceVideo;
use crate::viewer::sequence::{SequenceOutcome, SequenceWriter};

const REFERENCE: RenderSequenceCapture = RenderSequenceCapture {
  at: 600.0,
  step: 0.25,
  warm_up_frames: 0,
  frames: 1,
  temporal_samples: Some(2),
};

fn directory(name: &str) -> PathBuf {
  let directory: PathBuf = GeneratedResources::path(&format!("sequence_writer/{name}"));

  let _ = xrf_fs::remove_dir_all(&directory);
  xrf_fs::create_dir_all(&directory).expect("the directory to be made");

  directory
}

fn send_sample(events: &Sender<SequenceEvent>, sample: Option<u32>, shade: u8, flags: u8) {
  events
    .send(SequenceEvent::Shot {
      index: 0,
      sample,
      time: 600.0,
      picture: RenderCaptureCopy::new(move || {
        Ok(RenderCapture {
          width: 2,
          height: 1,
          pixels: [shade, shade, shade, 255].repeat(2),
          frame: 0,
        })
      }),
      flags: SequenceGBufferFlags {
        width: 2,
        height: 1,
        flags: vec![flags; 2],
      },
    })
    .expect("the writer to listen");
}

// A reference's frame is the mean of its samples, and its flags image the share of samples that held each flag.
#[test]
fn writes_a_references_frame_as_its_samples_mean_and_its_flags_shares() {
  let directory: PathBuf = directory("reference");
  let (events, receiver) = channel();

  send_sample(
    &events,
    Some(0),
    100,
    SequenceGBufferFlags::PLANT | SequenceGBufferFlags::GRASS,
  );
  send_sample(&events, Some(1), 201, SequenceGBufferFlags::PLANT);
  events.send(SequenceEvent::Finished).expect("the writer to listen");

  let outcome: SequenceOutcome = SequenceWriter::new(directory.clone(), &REFERENCE)
    .receive(&receiver)
    .expect("the sequence to be written");
  let picture: RgbaImage =
    ImageFileReader::read_rgba(directory.join("reference-000.png")).expect("the frame to be written");
  let flags: RgbaImage = ImageFileReader::read_rgba(directory.join("flags-000.png")).expect("the flags to be written");

  assert_eq!(outcome.times, vec![600.0]);
  assert_eq!((outcome.width, outcome.height), (2, 1));
  assert_eq!(picture.get_pixel(1, 0).0, [151, 151, 151, 255]);
  assert_eq!(flags.get_pixel(0, 0).0, [255, 128, 0, 255]);
}

// A sequence's frames have one sample each and are written as they arrive.
#[test]
fn writes_a_sequences_frame_as_it_comes() {
  let directory: PathBuf = directory("frames");
  let (events, receiver) = channel();

  send_sample(&events, None, 40, SequenceGBufferFlags::MOVED);
  events.send(SequenceEvent::Finished).expect("the writer to listen");

  SequenceWriter::new(
    directory.clone(),
    &RenderSequenceCapture {
      temporal_samples: None,
      ..REFERENCE
    },
  )
  .receive(&receiver)
  .expect("the sequence to be written");

  assert!(directory.join("frame-000.png").exists());
  assert_eq!(
    ImageFileReader::read_rgba(directory.join("flags-000.png"))
      .expect("the flags to be written")
      .get_pixel(0, 0)
      .0,
    [0, 0, 255, 255]
  );
}

#[test]
fn refuses_a_sample_out_of_order_and_a_sequence_that_stopped() {
  let (events, receiver) = channel();

  send_sample(&events, Some(1), 0, 0);

  assert!(
    SequenceWriter::new(directory("out-of-order"), &REFERENCE)
      .receive(&receiver)
      .is_err()
  );

  let (events, receiver) = channel();

  events
    .send(SequenceEvent::Stopped {
      error: XrfError::invalid("gone"),
    })
    .expect("the writer to listen");

  assert!(
    SequenceWriter::new(directory("stopped"), &REFERENCE)
      .receive(&receiver)
      .is_err()
  );
}

// A partial directory left behind would make the next save of the same name fail.
#[test]
fn removes_the_directory_of_a_sequence_that_fails_after_writing_frames() {
  let directory: PathBuf = directory("failed");
  let (events, receiver) = channel();

  send_sample(&events, None, 40, SequenceGBufferFlags::MOVED);
  events
    .send(SequenceEvent::Stopped {
      error: XrfError::invalid("gone"),
    })
    .expect("the writer to listen");

  assert!(
    SequenceWriter::new(
      directory.clone(),
      &RenderSequenceCapture {
        temporal_samples: None,
        frames: 2,
        ..REFERENCE
      },
    )
    .receive(&receiver)
    .is_err()
  );
  assert!(!directory.exists(), "the failed sequence's directory is removed");
}

// The video's file is removed with the directory, even though its writer has not finished it.
#[cfg(windows)]
#[test]
fn removes_the_directory_of_a_sequence_that_fails_while_writing_its_video() {
  let directory: PathBuf = directory("failed-video");
  let sequence: RenderSequenceCapture = RenderSequenceCapture {
    temporal_samples: None,
    frames: 2,
    ..REFERENCE
  };
  let video: SequenceVideo =
    SequenceVideo::new(&sequence, &MediaProbe::MEDIA_FOUNDATION, &directory).expect("Media Foundation to load");
  let (events, receiver) = channel();

  events
    .send(SequenceEvent::Shot {
      index: 0,
      sample: None,
      time: 600.0,
      picture: RenderCaptureCopy::new(|| {
        Ok(RenderCapture {
          width: 128,
          height: 72,
          pixels: vec![96; 128 * 72 * 4],
          frame: 0,
        })
      }),
      flags: SequenceGBufferFlags {
        width: 2,
        height: 1,
        flags: vec![0; 2],
      },
    })
    .expect("the writer to listen");
  events
    .send(SequenceEvent::Stopped {
      error: XrfError::invalid("gone"),
    })
    .expect("the writer to listen");

  assert!(
    SequenceWriter::new(directory.clone(), &sequence)
      .with_video(video)
      .receive(&receiver)
      .is_err()
  );
  assert!(
    !directory.exists(),
    "the failed sequence's directory is removed with its video"
  );
}

#[test]
fn refuses_a_sequence_name_that_is_taken_or_not_one_file_name() {
  let sequences: PathBuf = directory("names");

  xrf_fs::create_dir_all(sequences.join("taken")).expect("the taken sequence to be made");

  assert_eq!(
    LevelViewerDirectory::find_new_sequence(&sequences, "zaton").expect("a free name"),
    sequences.join("zaton")
  );

  for name in ["taken", "", ".hidden", "nested/zaton", "zaton?"] {
    assert!(
      LevelViewerDirectory::find_new_sequence(&sequences, name).is_err(),
      "'{name}' must not name a new sequence"
    );
  }
}
