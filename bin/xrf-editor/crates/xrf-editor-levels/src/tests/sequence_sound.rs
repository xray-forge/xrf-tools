use std::f32::consts::TAU;
use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use xrf_audio::{
  AudioAssetSource, AudioBus, AudioEngineParts, AudioEngineProfile, AudioEngineSettings, AudioEvent, AudioListener,
  AudioSceneEmitter, AudioSceneFrame, AudioSceneGeometry, AudioSceneMesh, AudioServer,
};
use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_level_presentation::{SequenceSoundFrame, SequenceSoundTee};
use xrf_renderer_contract::RenderSequenceCapture;
use xrf_testing::GeneratedResources;

use crate::viewer::sequence::{SequenceSound, SequenceSoundChunk, SequenceSoundOutcome};

// The viewer's defaults, with fewer frames.
const SEQUENCE: RenderSequenceCapture = RenderSequenceCapture {
  at: 600.0,
  step: 1.0 / 120.0,
  warm_up_frames: 60,
  frames: 48,
  temporal_samples: None,
};

// The sound clock starts when the level opens, so it is ahead of the picture clock of `SEQUENCE.at`.
const SOUND_AT: f64 = 601.9512;

fn at(index: u32) -> Duration {
  Duration::from_secs_f64(SOUND_AT + f64::from(index) * f64::from(SEQUENCE.step))
}

struct Sounds(HashMap<String, Arc<[u8]>>);

impl AudioAssetSource for Sounds {
  fn get_sound_scope(&self) -> &str {
    "sequence"
  }

  fn read_sound(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok(self.0.get(reference).map(|bytes| bytes.to_vec()))
  }
}

struct NoWalls;

impl AudioSceneGeometry for NoWalls {
  fn read_mesh(&self) -> XrfResult<AudioSceneMesh> {
    Ok(AudioSceneMesh::default())
  }
}

fn wav(samples: &[i16]) -> Arc<[u8]> {
  let length: u32 = (samples.len() * 2) as u32;
  let mut bytes: Vec<u8> = Vec::new();

  bytes.extend_from_slice(b"RIFF");
  bytes.extend_from_slice(&(36 + length).to_le_bytes());
  bytes.extend_from_slice(b"WAVEfmt ");
  bytes.extend_from_slice(&16u32.to_le_bytes());
  bytes.extend_from_slice(&1u16.to_le_bytes());
  bytes.extend_from_slice(&1u16.to_le_bytes());
  bytes.extend_from_slice(&48_000u32.to_le_bytes());
  bytes.extend_from_slice(&96_000u32.to_le_bytes());
  bytes.extend_from_slice(&2u16.to_le_bytes());
  bytes.extend_from_slice(&16u16.to_le_bytes());
  bytes.extend_from_slice(b"data");
  bytes.extend_from_slice(&length.to_le_bytes());
  samples
    .iter()
    .for_each(|sample| bytes.extend_from_slice(&sample.to_le_bytes()));

  bytes.into()
}

fn sounds() -> Arc<dyn AudioAssetSource> {
  let tone: Vec<i16> = (0..48_000)
    .map(|frame| ((TAU * 440.0 * frame as f32 / 48_000.0).sin() * 12_000.0) as i16)
    .collect();

  Arc::new(Sounds(HashMap::from([
    (String::from("tone"), wav(&tone)),
    (String::from("click"), wav(&[12_000; 4_800])),
  ])))
}

fn emitter(id: u64, sound: &str, position: [f32; 3]) -> AudioSceneEmitter {
  AudioSceneEmitter {
    id,
    sound: Arc::from(sound),
    bus: AudioBus::Ambience,
    position,
    velocity: [0.0; 3],
    // It starts before the sequence, so the sequence joins it midway.
    start: Duration::from_secs(590),
    offset: Duration::ZERO,
    stop: None,
    is_looped: true,
    is_2d: false,
    volume: 1.0,
    frequency: 1.0,
    min_distance: 2.0,
    max_distance: 80.0,
    base_volume: 1.0,
    is_occluded: true,
    has_reverb: true,
  }
}

// Frames are sent at sixty a second, as the world sends them. The video must receive exactly the file's sound.
fn record(name: &str, emitters: impl Fn(Duration) -> Vec<AudioSceneEmitter>) -> (SequenceSoundOutcome, Vec<u8>) {
  let directory: PathBuf = GeneratedResources::path(&format!("sequence_sound/{name}"));
  let AudioEngineParts { engine, .. } = AudioEngineParts::new(AudioEngineSettings::default());
  let server: AudioServer = AudioServer::start_on(engine, None, |_: AudioEvent| {}).expect("the server starts");
  let tee: SequenceSoundTee = SequenceSoundTee::default();
  let (video, heard) = mpsc::channel::<SequenceSoundChunk>();
  let sound: SequenceSound = SequenceSound::start(&SEQUENCE, &server, &tee, Some(video)).expect("the sound starts");
  let (assets, geometry): (Arc<dyn AudioAssetSource>, Arc<dyn AudioSceneGeometry>) = (sounds(), Arc::new(NoWalls));

  let _ = xrf_fs::remove_dir_all(&directory);
  xrf_fs::create_dir_all(&directory).expect("the directory to be made");

  for index in (0..SEQUENCE.warm_up_frames + SEQUENCE.frames).step_by(2) {
    let time: Duration = at(index);

    tee.send(SequenceSoundFrame {
      frame: Box::new(AudioSceneFrame {
        scene: 1,
        time,
        profile: AudioEngineProfile::Vanilla,
        is_audible: true,
        is_room_heard: true,
        listener: AudioListener {
          position: [(time - at(0)).as_secs_f32(), 0.0, 0.0],
          ..AudioListener::default()
        },
        heard: [true; AudioBus::COUNT],
        emitters: emitters(time),
      }),
      assets: Arc::clone(&assets),
      geometry: Arc::clone(&geometry),
    });
  }

  let outcome: SequenceSoundOutcome = sound.write(&directory).expect("the sound to be written");
  let bytes: Vec<u8> = xrf_fs::read(&outcome.file).expect("the sound to be read back");
  let mut sent: Vec<f32> = Vec::new();

  for chunk in &heard {
    assert_eq!(chunk.at, (sent.len() / 2) as u64, "each stretch follows the last");
    sent.extend(chunk.samples);
  }

  let written: Vec<f32> = bytes[58..]
    .as_chunks::<4>()
    .0
    .iter()
    .map(|sample| f32::from_le_bytes(*sample))
    .collect();

  assert!(sent == written, "the video was sent other sound than the file holds");

  (outcome, bytes)
}

fn lefts(bytes: &[u8]) -> Vec<f32> {
  bytes[58..]
    .as_chunks::<8>()
    .0
    .iter()
    .map(|pair| f32::from_le_bytes([pair[0], pair[1], pair[2], pair[3]]))
    .collect()
}

// Two equally loud tones on either side of a moving listener, and a click that starts between frames.
#[test]
fn writes_the_same_sound_for_two_sequences_from_one_time() {
  let emitters = |_: Duration| {
    vec![
      emitter(1, "tone", [0.0, 0.0, 4.0]),
      emitter(2, "tone", [3.0, 0.0, 2.0]),
      emitter(3, "tone", [-3.0, 0.0, 2.0]),
      AudioSceneEmitter {
        start: at(0) + Duration::from_secs_f64(0.7123),
        is_looped: false,
        is_2d: true,
        ..emitter(4, "click", [0.0; 3])
      },
    ]
  };
  let (first, first_bytes) = record("first", emitters);
  let (second, second_bytes) = record("second", emitters);
  let frames: usize = (first_bytes.len() - 58) / 8;

  assert_eq!(first.rate, 48_000);
  assert_eq!(first.channels, 2);
  assert_eq!(&first_bytes[..4], b"RIFF");
  // 400 samples per frame at 120 frames a second.
  assert_eq!(frames, 48 * 400);
  assert_eq!(first.offsets.len(), 48);
  assert_eq!(first.offsets[1], 400);
  assert_eq!(first.offsets[47], 47 * 400);
  assert!(lefts(&first_bytes).iter().any(|sample| sample.abs() > 0.01));
  assert_eq!(first.offsets, second.offsets);
  assert!(first_bytes == second_bytes, "the two sequences' sounds differ");
}

#[test]
fn refuses_a_second_sequences_sound_while_one_records() {
  let AudioEngineParts { engine, .. } = AudioEngineParts::new(AudioEngineSettings::default());
  let server: AudioServer = AudioServer::start_on(engine, None, |_: AudioEvent| {}).expect("the server starts");
  let tee: SequenceSoundTee = SequenceSoundTee::default();
  let first: SequenceSound = SequenceSound::start(&SEQUENCE, &server, &tee, None).expect("the sound starts");

  assert!(SequenceSound::start(&SEQUENCE, &server, &tee, None).is_err());

  drop(first);

  assert!(SequenceSound::start(&SEQUENCE, &server, &tee, None).is_ok());
}

// Only frames from `named` on include the click.
fn first_heard(name: &str, start: Duration, named: Duration) -> Option<usize> {
  let (_, bytes) = record(name, |time| {
    (time >= named)
      .then(|| AudioSceneEmitter {
        start,
        is_looped: false,
        is_2d: true,
        ..emitter(1, "click", [0.0; 3])
      })
      .into_iter()
      .collect()
  });

  lefts(&bytes).iter().position(|sample| *sample != 0.0)
}

// One click starts with the frame that names it; the other is named ahead of a start between two frames.
#[test]
fn lands_a_sound_on_the_sample_its_start_falls_on() {
  let between: Duration = at(0) + Duration::from_secs_f64(0.7123);

  // The file starts at the first frame read back, after the warm-up of 60.
  assert_eq!(first_heard("with-a-frame", at(86), at(86)), Some(26 * 400));
  assert_eq!(
    first_heard("between-frames", between, at(0)),
    Some(((0.7123 - 0.5) * 48_000.0_f64).round() as usize)
  );
}
