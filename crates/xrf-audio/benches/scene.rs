//! What one control tick of a level's sound costs with the mixer period it steers: a scene of 2048 looping spatial
//! emitters on a 2 m grid around the listener under the extended profile, so every one is simulated each tick, about
//! 1400 are in range, and the 1024 loudest hold voices. Rendered at 48 kHz, where a tick is 480 frames.
//!
//! Dry: Steam Audio's acoustics are their own feature and thread.

use std::f32::consts::TAU;
use std::hint::black_box;
use std::sync::Arc;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_audio::{
  AudioAssetSource, AudioBus, AudioEngineProfile, AudioEngineSettings, AudioListener, AudioSceneEmitter,
  AudioSceneFrame, AudioSceneProducer, AudioSceneReport, OfflineSession,
};
use xrf_error::XrfResult;

/// The output rate, and frames one control tick renders.
const RATE: u32 = 48_000;
const TICK: usize = 480;

/// Emitters along each side of the grid, and the metres between them.
const COLUMNS: usize = 64;
const ROWS: usize = 32;
const SPACING: f32 = 2.0;

/// The reference every emitter plays.
const TONE: &str = "ambient\\tone";

/// Ticks rendered before measuring, a second, so every voice is started and its fades settled.
const WARM_TICKS: usize = 100;

/// The scene's one sound, read from memory.
struct Sounds {
  tone: Vec<u8>,
}

impl AudioAssetSource for Sounds {
  fn get_sound_scope(&self) -> &str {
    "bench"
  }

  fn read_sound(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok((reference == TONE).then(|| self.tone.clone()))
  }
}

/// Two seconds of a mono 16-bit tone at 22.05 kHz, as a WAV file: an ambient loop, decoded whole by the bank.
fn tone() -> Vec<u8> {
  let rate: u32 = 22_050;
  let samples: Vec<i16> = (0..rate * 2)
    .map(|frame| (8000.0 * (TAU * 220.0 * frame as f32 / rate as f32).sin()) as i16)
    .collect();
  let length: u32 = u32::try_from(samples.len() * 2).expect("a short tone");
  let mut bytes: Vec<u8> = Vec::with_capacity(44 + samples.len() * 2);

  bytes.extend_from_slice(b"RIFF");
  bytes.extend_from_slice(&(36 + length).to_le_bytes());
  bytes.extend_from_slice(b"WAVEfmt ");
  bytes.extend_from_slice(&16_u32.to_le_bytes());
  bytes.extend_from_slice(&1_u16.to_le_bytes());
  bytes.extend_from_slice(&1_u16.to_le_bytes());
  bytes.extend_from_slice(&rate.to_le_bytes());
  bytes.extend_from_slice(&(rate * 2).to_le_bytes());
  bytes.extend_from_slice(&2_u16.to_le_bytes());
  bytes.extend_from_slice(&16_u16.to_le_bytes());
  bytes.extend_from_slice(b"data");
  bytes.extend_from_slice(&length.to_le_bytes());

  for sample in samples {
    bytes.extend_from_slice(&sample.to_le_bytes());
  }

  bytes
}

fn emitter(id: usize) -> AudioSceneEmitter {
  let (column, row) = (id % COLUMNS, id / COLUMNS);

  AudioSceneEmitter {
    id: id as u64,
    sound: Arc::from(TONE),
    bus: if id.is_multiple_of(2) {
      AudioBus::Ambience
    } else {
      AudioBus::World
    },
    position: [
      (column as f32 - COLUMNS as f32 / 2.0) * SPACING,
      0.0,
      (row as f32 - ROWS as f32 / 2.0) * SPACING,
    ],
    start: Duration::ZERO,
    offset: Duration::from_millis((id as u64 * 37) % 2000),
    stop: None,
    is_looped: true,
    is_2d: false,
    volume: 1.0,
    frequency: 1.0,
    min_distance: 2.0,
    max_distance: 50.0,
    base_volume: 1.0,
    has_reverb: true,
  }
}

/// The session rendering, and the producer that holds its scene open.
struct Playing {
  session: OfflineSession,
  _producer: AudioSceneProducer,
}

/// A session playing the grid, warmed a second past its start.
fn playing() -> Playing {
  let mut session: OfflineSession = OfflineSession::new(AudioEngineSettings::default(), RATE);
  let mut producer: AudioSceneProducer = session.open_scene(Arc::new(Sounds { tone: tone() }), None);
  let frame: AudioSceneFrame = AudioSceneFrame {
    scene: 1,
    time: Duration::ZERO,
    profile: AudioEngineProfile::Extended,
    is_audible: true,
    is_room_heard: true,
    listener: AudioListener::default(),
    heard: [true; AudioBus::COUNT],
    emitters: (0..COLUMNS * ROWS).map(emitter).collect(),
  };

  producer.send(Box::new(frame)).expect("the scene takes its first frame");

  let mut out: Vec<f32> = vec![0.0; TICK * 2];

  for _ in 0..WARM_TICKS {
    session.render_into(&mut out);
  }

  let report: AudioSceneReport = session.describe_scene(1).expect("the scene is open");

  assert_eq!(report.real_voices, 1024, "the loudest in range hold every target");

  Playing {
    session,
    _producer: producer,
  }
}

fn bench_scene(criterion: &mut Criterion) {
  let mut playing: Playing = playing();
  let mut out: Vec<f32> = vec![0.0; TICK * 2];
  let mut group = criterion.benchmark_group("scene");

  group.bench_function("tick/2048_emitters", |bencher| {
    bencher.iter(|| {
      playing.session.render_into(black_box(&mut out));
      black_box(out[0])
    });
  });

  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_scene
}
criterion_main!(benches);
