use std::sync::Arc;

use xrf_error::XrfResult;

use crate::fixtures::{FlacFixture, WaveFixture};
use crate::{LosslessDecoder, SoundHeader, SoundSource};

const RATE: u32 = 48_000;

/// Returns `frames` of noise, interleaved over `channels`.
fn noise(channels: u16, frames: usize) -> Vec<i16> {
  let mut random: u32 = 0x2545_F491;

  (0..frames * usize::from(channels))
    .map(|_| {
      random ^= random << 13;
      random ^= random >> 17;
      random ^= random << 5;

      (random >> 16) as i16
    })
    .collect()
}

fn decode_whole(bytes: Vec<u8>) -> XrfResult<Vec<f32>> {
  let mut source: SoundSource = SoundSource::open(bytes.into())?;
  let mut samples: Vec<f32> = Vec::new();
  let mut packet: Vec<f32> = Vec::new();

  while source.decode_next(&mut packet)?.is_some() {
    samples.extend_from_slice(&packet);
  }

  Ok(samples)
}

#[test]
fn a_wave_and_a_flac_of_one_recording_decode_alike() -> XrfResult {
  for channels in [1, 2] {
    let samples: Vec<i16> = noise(channels, 10_000);
    let wave: Vec<u8> = WaveFixture::sound(RATE, channels, &samples);
    let flac: Vec<u8> = FlacFixture::sound(RATE, channels, &samples);
    let expected: Vec<f32> = samples.iter().map(|sample| f32::from(*sample) / 32_768.0).collect();

    assert_eq!(
      SoundHeader::read_from_bytes(&flac)?,
      SoundHeader::read_from_bytes(&wave)?
    );
    assert_eq!(decode_whole(wave)?, expected);
    assert_eq!(decode_whole(flac)?, expected);
  }

  Ok(())
}

#[test]
fn a_flac_seeks_to_the_packet_that_holds_the_frame() -> XrfResult {
  let samples: Vec<i16> = noise(2, 20_000);
  let bytes: Arc<[u8]> = FlacFixture::sound(RATE, 2, &samples).into();
  let mut decoder: LosslessDecoder = LosslessDecoder::open(bytes)?;
  let mut packet: Vec<f32> = Vec::new();

  for frame in [0, 1, 4_095, 4_096, 19_999, 9_000, 3] {
    decoder.seek(frame)?;

    let first: u64 = decoder.decode_next(&mut packet)?.expect("a frame inside the sound");
    let offset: usize = usize::try_from(frame - first).expect("a packet at or before the frame") * 2;

    assert_eq!(
      packet[offset],
      f32::from(samples[usize::try_from(frame).expect("a short sound") * 2]) / 32_768.0,
      "a seek to {frame}"
    );
  }

  Ok(())
}

#[test]
fn a_flac_without_its_length_is_refused() {
  let bytes: Vec<u8> = FlacFixture::sound_without_length(RATE, 1, &noise(1, 100));
  let error: String = SoundHeader::read_from_bytes(&bytes).expect_err("no length").to_string();

  assert!(error.contains("does not state its length"), "{error}");
}
