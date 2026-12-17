use std::sync::Arc;
use std::time::Duration;

use assert_no_alloc::{assert_no_alloc, reset_violation_count, violation_count};
use xrf_audio_scene::AudioBus;

use crate::control::audio_play::AudioPlay;
use crate::control::engine::audio_engine_parts::AudioEngineParts;
use crate::decode::decoded_sound::DecodedSound;
use crate::decode::sound_channels::SoundChannels;
use crate::mixer::peak_limiter::PeakLimiter;
use crate::mixer::tap::audio_tap::AudioTap;
use crate::output::offline::offline_render::OfflineRender;
use crate::tests::fixtures::{RATE, engine, looped, sine};

/// `samples` samples of noise up to `peak` either way, the same every run.
fn noise(samples: usize, peak: f32) -> Vec<f32> {
  let mut state: u32 = 0x9e37_79b9;

  (0..samples)
    .map(|_| {
      state ^= state << 13;
      state ^= state >> 17;
      state ^= state << 5;

      (state as f32 / u32::MAX as f32 * 2.0 - 1.0) * peak
    })
    .collect()
}

/// `samples` limited in calls of `frames` frames.
fn limit(samples: &[f32], frames: usize) -> Vec<f32> {
  let mut limiter: PeakLimiter = PeakLimiter::new(RATE);
  let mut out: Vec<f32> = samples.to_vec();

  for block in out.chunks_mut(frames * 2) {
    limiter.apply(block);
  }

  out
}

fn to_bits(samples: &[f32]) -> Vec<u32> {
  samples.iter().map(|sample| sample.to_bits()).collect()
}

#[test]
fn never_passes_full_scale_whatever_the_blocks() {
  for peak in [1.01, 1.5, 4.0, 60.0] {
    let samples: Vec<f32> = noise(RATE as usize, peak);
    let whole: Vec<f32> = limit(&samples, samples.len());

    assert!(
      whole.iter().all(|sample| sample.abs() <= 1.0),
      "past full scale at {peak}"
    );
    assert!(
      whole.iter().any(|sample| sample.abs() > 0.9),
      "turned down too far at {peak}"
    );

    for frames in [1, 7, 256, 480] {
      assert_eq!(
        to_bits(&limit(&samples, frames)),
        to_bits(&whole),
        "{peak} in calls of {frames}"
      );
    }
  }
}

#[test]
fn leaves_what_stays_within_full_scale_bit_for_bit() {
  let mut samples: Vec<f32> = noise(RATE as usize, 1.0);

  samples[..6].copy_from_slice(&[1.0, -1.0, 0.0, -0.0, f32::MIN_POSITIVE / 2.0, -1e-30]);

  assert_eq!(to_bits(&limit(&samples, 256)), to_bits(&samples));
}

#[test]
fn comes_back_to_exactly_one_at_its_rate() {
  for rate in [44_100, RATE, 192_000] {
    let mut limiter: PeakLimiter = PeakLimiter::new(rate);
    let mut burst: [f32; 2] = [2.0, 0.0];
    let mut quiet: Vec<f32> = vec![0.25; rate as usize * 4];

    limiter.apply(&mut burst);
    limiter.apply(&mut quiet);

    let gains: Vec<f32> = quiet.iter().step_by(2).map(|sample| sample * 4.0).collect();
    // A tenth of a second after the burst took the gain to a half, the reduction is down to 1/e of that.
    let released: f32 = gains[rate as usize / 10 - 1];

    assert_eq!(burst, [1.0, 0.0]);
    assert!(
      (released - (1.0 - 0.5 * (-1.0_f32).exp())).abs() < 0.001,
      "{rate}: {released}"
    );
    assert!(gains.is_sorted(), "the gain only rises");
    assert_eq!(gains[rate as usize * 3 / 2], 1.0, "{rate}");
  }
}

#[test]
fn turns_both_channels_down_together() {
  let samples: Vec<f32> = noise(4800, 3.0).into_iter().flat_map(|it| [it, it * -0.25]).collect();

  for [left, right] in limit(&samples, 256).as_chunks::<2>().0 {
    assert!((left * -0.25 - right).abs() < 1e-6, "{left} and {right}");
  }
}

#[test]
fn silences_a_sample_that_is_no_number_and_holds_its_gain() {
  for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
    let mut limiter: PeakLimiter = PeakLimiter::new(RATE);
    let mut block: [f32; 6] = [0.5, 0.5, bad, 0.25, 0.75, bad];

    limiter.apply(&mut block);

    assert_eq!(block, [0.5, 0.5, 0.0, 0.25, 0.75, 0.0]);
  }
}

// The device never hears past full scale and the limiter allocates nothing, while a tap keeps the mix as loud as it is.
#[test]
fn limits_what_the_mixer_plays_and_not_what_is_tapped() {
  let sound: Arc<DecodedSound> = Arc::new(sine(RATE, RATE as usize, 1000.0, 0.8, SoundChannels::Stereo));
  let AudioEngineParts { mut engine, mixer } = engine(4);
  let mut render: OfflineRender = OfflineRender::new(mixer, RATE);
  let mut out: Vec<f32> = vec![0.0; 4800 * 2];

  for _ in 0..3 {
    engine
      .play(AudioPlay::new(looped(&sound), AudioBus::World))
      .expect("a voice starts");
  }

  let mut tap: AudioTap = engine.open_tap(Duration::from_secs(1)).expect("the tap opens");

  reset_violation_count();
  assert_no_alloc(|| render.render_into(&mut out));

  assert_eq!(violation_count(), 0);
  assert!(out.iter().all(|sample| sample.abs() <= 1.0));
  assert!(out.iter().any(|sample| sample.abs() > 0.95));

  let block = tap.read().expect("the stream runs").expect("a block is tapped");

  assert!(block.samples.iter().any(|sample| sample.abs() > 2.0));
}
