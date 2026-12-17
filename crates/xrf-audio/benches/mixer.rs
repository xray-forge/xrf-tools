//! What one mixer period costs with every voice of the pool playing: the cost gate's scene, 1024 looping mono voices at
//! a hundredth of their gain over every bus, rendered at 48 kHz in 480-frame periods.
//!
//! A source at 44.1 kHz is resampled, one at 48 kHz copied, and one at no gain skipped. Moving, every copied voice
//! takes a new gain and pan before each period, as a level's do while the listener walks. The limiter's two play one
//! voice, within full scale and at four times it, so its own cost shows. The gate's own figures, as a share of the
//! period, are `benchmarks/xrf-audio/20261104053000-block-wise-resampler.md`.

use std::f32::consts::TAU;
use std::hint::black_box;
use std::sync::Arc;

use xrf_audio::{
  AudioBus, AudioEngine, AudioEngineParts, AudioEngineSettings, AudioPlay, AudioVoiceId, DecodedSound, OfflineRender,
  SoundChannels, VoiceSource,
};
use xrf_bench::{Criterion, bench_main};

/// The output rate, and frames a period renders.
const RATE: u32 = 48_000;
const PERIOD: usize = 480;

/// Voices playing, of the default pool's 1056.
const VOICES: usize = 1024;

/// Periods rendered before measuring, so every voice is taken up and its ramps settled.
const WARM_PERIODS: usize = 50;

/// Six seconds of a mono tone at `rate`, long enough that no voice wraps inside a measured run's first loop.
fn tone(rate: u32) -> Arc<DecodedSound> {
  let frames: usize = rate as usize * 6;
  let samples: Vec<f32> = (0..frames)
    .map(|frame| 0.5 * (TAU * 220.0 * frame as f32 / rate as f32).sin())
    .collect();

  Arc::new(DecodedSound::new(rate, SoundChannels::Mono, samples))
}

/// The mixer rendering, the engine that owns its voices, kept beside it so none is retired while it is measured, and
/// the voices it plays.
struct Playing {
  render: OfflineRender,
  engine: AudioEngine,
  voices: Vec<AudioVoiceId>,
}

/// A mixer with `voices` voices looping `sound` at `gain`, warmed past its first periods.
fn playing(sound: &Arc<DecodedSound>, voices: usize, gain: f32) -> Playing {
  let AudioEngineParts { mut engine, mixer } = AudioEngineParts::new(AudioEngineSettings::default());

  let ids: Vec<AudioVoiceId> = (0..voices)
    .map(|index| {
      engine
        .play(AudioPlay {
          gain,
          ..AudioPlay::new(
            VoiceSource::Decoded {
              sound: Arc::clone(sound),
              start_frame: index as u64 * 97,
              is_looped: true,
            },
            AudioBus::ALL[index % AudioBus::COUNT],
          )
        })
        .expect("a voice starts")
    })
    .collect();

  let mut render: OfflineRender = OfflineRender::new(mixer, RATE);
  let mut out: Vec<f32> = vec![0.0; PERIOD * 2];

  for _ in 0..WARM_PERIODS {
    render.render_into(&mut out);
  }

  assert!(
    out.iter().any(|sample| *sample != 0.0) || gain == 0.0,
    "the voices are heard"
  );
  assert_eq!(engine.get_playing_count(), voices, "every voice plays");

  Playing {
    render,
    engine,
    voices: ids,
  }
}

fn bench_mixer(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("mixer");

  for (name, rate, voices, gain) in [
    ("render/resampled", 44_100, VOICES, 0.01),
    ("render/copied", RATE, VOICES, 0.01),
    ("render/silent", 44_100, VOICES, 0.0),
    ("limiter/idle", RATE, 1, 1.0),
    ("limiter/limiting", RATE, 1, 8.0),
  ] {
    let mut playing: Playing = playing(&tone(rate), voices, gain);
    let mut out: Vec<f32> = vec![0.0; PERIOD * 2];

    group.bench_function(name, |bencher| {
      bencher.iter(|| {
        playing.render.render_into(black_box(&mut out));
        black_box(out[0])
      });
    });
  }

  let mut playing: Playing = playing(&tone(RATE), VOICES, 0.01);
  let mut out: Vec<f32> = vec![0.0; PERIOD * 2];
  let mut gains: [f32; 2] = [0.4, 0.9];

  group.bench_function("render/moving", |bencher| {
    bencher.iter(|| {
      gains.reverse();

      for voice in &playing.voices {
        playing.engine.set_voice_gain(*voice, gains[0] * 0.01);
        playing.engine.set_voice_pan(*voice, gains);
      }

      playing.render.render_into(black_box(&mut out));
      black_box(out[0])
    });
  });

  group.finish();
}

bench_main!(bench_mixer);
