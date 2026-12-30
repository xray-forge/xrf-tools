#![expect(
  unsafe_code,
  reason = "reads the written video back through Media Foundation's COM calls"
)]

use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

use windows::Win32::Media::MediaFoundation::{
  IMFSample, IMFSourceReader, MF_SOURCE_READER_FIRST_AUDIO_STREAM, MF_SOURCE_READER_FIRST_VIDEO_STREAM,
  MF_SOURCE_READERF_ENDOFSTREAM, MFCreateSourceReaderFromURL,
};
use windows::core::{HSTRING, PCWSTR};
use xrf_image::{Rgba, RgbaImage};
use xrf_renderer_contract::RenderSequenceCapture;
use xrf_testing::GeneratedResources;

use crate::viewer::recording::writer::{
  MediaProbe, MediaSession, RecordFormat, RecordSample, RecordSoundFormat, RecordSummary, RecordWriter,
};
use crate::viewer::sequence::{SequenceSoundChunk, SequenceVideo, SequenceVideoOutcome};

const SEQUENCE: RenderSequenceCapture = RenderSequenceCapture {
  at: 600.0,
  step: 1.0 / 60.0,
  warm_up_frames: 0,
  frames: 30,
  temporal_samples: None,
};

// Sound frames per sequence frame at 48 kHz.
const FRAME_SOUND: u64 = 800;

const TICKS: i64 = 10_000_000;

fn directory(name: &str) -> PathBuf {
  let directory: PathBuf = GeneratedResources::path(&format!("sequence_video/{name}"));

  let _ = xrf_fs::remove_dir_all(&directory);
  xrf_fs::create_dir_all(&directory).expect("the directory to be made");

  directory
}

#[derive(Debug, Default)]
struct ReadStream {
  samples: u32,
  first: Option<i64>,
  end: i64,
}

fn read_stream(file: &Path, stream: u32) -> ReadStream {
  let _session: MediaSession = MediaSession::start().expect("Media Foundation to start");
  let path: HSTRING = HSTRING::from(file.as_os_str());
  let mut read: ReadStream = ReadStream::default();

  // SAFETY: a reader of this function's own, released before the session shuts down.
  unsafe {
    let reader: IMFSourceReader = MFCreateSourceReaderFromURL(PCWSTR(path.as_ptr()), None).expect("the file to open");

    loop {
      let mut flags: u32 = 0;
      let mut time: i64 = 0;
      let mut sample: Option<IMFSample> = None;

      reader
        .ReadSample(
          stream,
          0,
          None,
          Some(&raw mut flags),
          Some(&raw mut time),
          Some(&raw mut sample),
        )
        .expect("a sample to be read");

      if let Some(sample) = sample {
        read.samples += 1;
        read.first.get_or_insert(time);
        read.end = read
          .end
          .max(time + sample.GetSampleDuration().expect("the sample's duration"));
      }

      if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
        break;
      }
    }
  }

  read
}

fn sound_of(index: u32) -> SequenceSoundChunk {
  SequenceSoundChunk {
    at: u64::from(index) * FRAME_SOUND,
    samples: (0..FRAME_SOUND * 2)
      .map(|sample| ((sample / 2) as f32 * 0.05).sin() * 0.5)
      .collect(),
  }
}

// The sound trails the frames by two, as a sequence's does, and the rest arrives after the last frame.
fn write_and_read(name: &str, width: u32, height: u32) {
  let directory: PathBuf = directory(name);
  let mut video: SequenceVideo =
    SequenceVideo::new(&SEQUENCE, &MediaProbe::MEDIA_FOUNDATION, &directory).expect("Media Foundation to load");
  let sound: Sender<SequenceSoundChunk> = video.take_sound().expect("the sound's way in");

  assert!(video.take_sound().is_none(), "the sound's way in is taken once");

  for index in 0..SEQUENCE.frames {
    let shade: u8 = (index * 8) as u8;

    if let Some(behind) = index.checked_sub(2) {
      sound.send(sound_of(behind)).expect("the video to take the sound");
    }

    video
      .write_frame(
        index,
        &RgbaImage::from_pixel(width, height, Rgba([shade, 255 - shade, 64, 255])),
      )
      .expect("the frame to be written");
  }

  for index in SEQUENCE.frames - 2..SEQUENCE.frames {
    sound.send(sound_of(index)).expect("the video to take the sound");
  }

  drop(sound);

  let outcome: SequenceVideoOutcome = video.finish().expect("the video to be written");
  let video: ReadStream = read_stream(&outcome.file, MF_SOURCE_READER_FIRST_VIDEO_STREAM.0.cast_unsigned());
  let audio: ReadStream = read_stream(&outcome.file, MF_SOURCE_READER_FIRST_AUDIO_STREAM.0.cast_unsigned());
  let sequence_end: i64 = i64::from(SEQUENCE.frames) * TICKS / 60;

  assert_eq!(outcome.file, directory.join("sequence.mp4"));
  assert_eq!((outcome.width, outcome.height), (width & !1, height & !1));
  assert_eq!(outcome.frames, SEQUENCE.frames);
  assert!((outcome.duration - 0.5).abs() < 1e-6, "{outcome:?}");
  assert!(!outcome.encoder.is_empty());
  assert_eq!(video.samples, SEQUENCE.frames, "{video:?}");
  // A reordered frame would start the picture a frame behind the sound.
  assert_eq!(
    (video.first, audio.first),
    (Some(0), Some(0)),
    "{outcome:?} {video:?} {audio:?}"
  );
  assert!((video.end - sequence_end).abs() <= 1, "{video:?}");
  // AAC packets hold 1024 frames, so the sound ends within one packet of the picture.
  assert!((audio.end - sequence_end).abs() <= 1024 * TICKS / 48_000, "{audio:?}");
}

// Too small for a GPU encoder, so Microsoft's software encoder writes it.
#[test]
fn writes_a_small_sequences_frames_and_sound_as_one_video() {
  write_and_read("small", 129, 73);
}

// This uses the GPU's encoder when it has one.
#[test]
fn writes_a_sequences_frames_and_sound_as_one_video() {
  write_and_read("larger", 321, 181);
}

// Above the throughput of H.264 level 5.2, so the stream must declare a higher level.
#[test]
fn writes_the_viewers_widest_sequence_at_its_default_step() {
  let file: PathBuf = directory("widest").join("sequence.mp4");
  let (width, height): (u32, u32) = (3730, 1930);
  let step: Duration = Duration::from_secs_f64(1.0 / 120.0);
  let mut writer: RecordWriter = RecordWriter::start(
    file.clone(),
    RecordFormat {
      width,
      height,
      frame: step,
      sound: None,
    },
  )
  .expect("the writer to take the size and rate");

  for index in 0..12u32 {
    writer
      .write(RecordSample::Frame {
        bgra: vec![(index * 20) as u8; width as usize * height as usize * 4],
        time: step * index,
        duration: step,
      })
      .expect("the frame to be written");
  }

  let summary: RecordSummary = writer.finish().expect("the video to be finished");
  let video: ReadStream = read_stream(&file, MF_SOURCE_READER_FIRST_VIDEO_STREAM.0.cast_unsigned());

  assert_eq!(summary.frames, 12, "{summary:?}");
  assert_eq!((video.samples, video.first), (12, Some(0)), "{summary:?} {video:?}");
  assert!((video.end - TICKS / 10).abs() <= 1, "{summary:?} {video:?}");
}

// A dropped block must not slide the resampled sound after it.
#[test]
fn writes_sound_from_a_rate_aac_does_not_take() {
  let file: PathBuf = directory("resampled").join("sequence.mp4");
  let (width, height): (u32, u32) = (320, 180);
  let step: Duration = Duration::from_secs_f64(1.0 / 60.0);
  let mut writer: RecordWriter = RecordWriter::start(
    file.clone(),
    RecordFormat {
      width,
      height,
      frame: step,
      sound: Some(RecordSoundFormat {
        rate: 96_000,
        channels: 2,
      }),
    },
  )
  .expect("the writer to take the sound's rate");

  for index in 0..30u32 {
    // Blocks of 256 frames at 96 kHz, one skipped as when a full tap drops it.
    for block in (index * 1600 / 256)..((index + 1) * 1600 / 256) {
      if block != 40 {
        writer
          .write(RecordSample::Sound {
            samples: vec![0.25; 512],
            at: u64::from(block) * 256,
          })
          .expect("the sound to be written");
      }
    }

    writer
      .write(RecordSample::Frame {
        bgra: vec![128; width as usize * height as usize * 4],
        time: step * index,
        duration: step,
      })
      .expect("the frame to be written");
  }

  writer.finish().expect("the video to be finished");

  let audio: ReadStream = read_stream(&file, MF_SOURCE_READER_FIRST_AUDIO_STREAM.0.cast_unsigned());

  assert_eq!(audio.first, Some(0), "{audio:?}");
  assert!((audio.end - TICKS / 2).abs() <= 1024 * TICKS / 48_000, "{audio:?}");
}

// A sequence's sound can trail by seconds while a level's walls build.
#[test]
fn writes_frames_handed_over_seconds_ahead_of_their_sound() {
  let file: PathBuf = directory("frames-ahead").join("sequence.mp4");
  let (width, height): (u32, u32) = (640, 360);
  let step: Duration = Duration::from_secs_f64(1.0 / 60.0);
  let frames: u32 = 300;
  let mut writer: RecordWriter = RecordWriter::start(
    file.clone(),
    RecordFormat {
      width,
      height,
      frame: step,
      sound: Some(RecordSoundFormat {
        rate: 48_000,
        channels: 2,
      }),
    },
  )
  .expect("the writer to start");

  for index in 0..frames {
    writer
      .write(RecordSample::Frame {
        bgra: vec![(index % 256) as u8; width as usize * height as usize * 4],
        time: step * index,
        duration: step,
      })
      .expect("the frame to be written");
  }

  for index in 0..frames {
    writer
      .write(RecordSample::Sound {
        samples: vec![0.25; 800 * 2],
        at: u64::from(index) * 800,
      })
      .expect("the sound to be written");
  }

  writer.finish().expect("the video to be finished");

  let video: ReadStream = read_stream(&file, MF_SOURCE_READER_FIRST_VIDEO_STREAM.0.cast_unsigned());
  let audio: ReadStream = read_stream(&file, MF_SOURCE_READER_FIRST_AUDIO_STREAM.0.cast_unsigned());

  assert_eq!(
    (video.samples, video.first, audio.first),
    (frames, Some(0), Some(0)),
    "{video:?} {audio:?}"
  );
  // The file's timescale rounds frame times by well under a millisecond.
  assert!((video.end - 5 * TICKS).abs() <= TICKS / 1000, "{video:?}");
  assert!((audio.end - 5 * TICKS).abs() <= 1024 * TICKS / 48_000, "{audio:?}");
}

// A failed sequence removes its directory right after dropping its video, so the drop must leave the file closed.
#[test]
fn closes_the_file_of_a_writer_dropped_unfinished() {
  let file: PathBuf = directory("dropped").join("sequence.mp4");
  let (width, height): (u32, u32) = (640, 360);
  let step: Duration = Duration::from_secs_f64(1.0 / 60.0);
  let mut writer: RecordWriter = RecordWriter::start(
    file.clone(),
    RecordFormat {
      width,
      height,
      frame: step,
      sound: None,
    },
  )
  .expect("the writer to start");

  for index in 0..30u32 {
    writer
      .write(RecordSample::Frame {
        bgra: vec![(index * 8) as u8; width as usize * height as usize * 4],
        time: step * index,
        duration: step,
      })
      .expect("the frame to be written");
  }

  drop(writer);

  // Opened sharing nothing, which fails while any handle to the file is still open.
  let opened = xrf_fs::OpenOptions::new().read(true).share_mode(0).open(&file);

  assert!(opened.is_ok(), "the dropped writer still holds its file: {opened:?}");
}

#[test]
fn hands_a_frame_over_blue_first_at_its_even_size() {
  let picture: RgbaImage = RgbaImage::from_fn(3, 3, |x, y| Rgba([x as u8, y as u8, 10 + x as u8, 255]));

  assert_eq!(
    SequenceVideo::copy_bgra(&picture, 2, 2),
    [10, 0, 0, 255, 11, 0, 1, 255, 10, 1, 0, 255, 11, 1, 1, 255]
  );
}

#[test]
fn refuses_a_video_where_media_foundation_does_not_load() {
  let error: String = SequenceVideo::new(
    &SEQUENCE,
    &MediaProbe::new(&["xrf-no-such-library.dll"]),
    &directory("refused"),
  )
  .err()
  .expect("the video to be refused");

  assert!(error.contains("xrf-no-such-library.dll"), "{error}");
  assert!(error.contains("Media Feature Pack"), "{error}");
}
