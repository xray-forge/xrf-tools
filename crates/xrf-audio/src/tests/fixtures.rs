use std::f32::consts::TAU;
use std::sync::Arc;

use xrf_audio_scene::AudioBus;
use xrf_collections::HashMap;
use xrf_error::XrfResult;

use crate::control::audio_play::AudioPlay;
use crate::control::engine::audio_engine::AudioEngine;
use crate::control::engine::audio_engine_parts::AudioEngineParts;
use crate::control::engine::audio_engine_settings::AudioEngineSettings;
use crate::decode::decoded_sound::DecodedSound;
use crate::decode::sound_channels::SoundChannels;
use crate::decode::sound_decoder::SoundDecoder;
use crate::decode::sound_format::SoundFormat;
use crate::decode::stream::sound_stream::SoundStream;
use crate::decode::stream::sound_stream_start::SoundStreamStart;
use crate::decode::stream::stream_reader::StreamReader;
use crate::scene::host::audio_asset_source::AudioAssetSource;
use crate::voice::audio_voice_id::AudioVoiceId;
use crate::voice::voice_source::VoiceSource;

/// Sample rate of the tests' renders and sounds.
pub(crate) const RATE: u32 = 48_000;

/// Asset source of sounds held in memory by reference.
pub(crate) struct MemorySounds(pub(crate) HashMap<String, Arc<[u8]>>);

impl AudioAssetSource for MemorySounds {
  fn get_sound_scope(&self) -> &str {
    "memory"
  }

  fn read_sound(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok(self.0.get(reference).map(|bytes| bytes.to_vec()))
  }
}

/// Creates `seconds` of a 440 Hz mono sine at half scale, as 16-bit PCM.
pub(crate) fn tone(seconds: f32) -> Arc<[u8]> {
  let samples: Vec<i16> = (0..(RATE as f32 * seconds) as u32)
    .map(|frame| ((TAU * 440.0 * frame as f32 / RATE as f32).sin() * 16_000.0) as i16)
    .collect();

  wav(RATE, 1, &samples)
}

/// Creates a sine of `frequency` at `amplitude`, `frames` long at `rate`, the same in every channel.
pub(crate) fn sine(rate: u32, frames: usize, frequency: f32, amplitude: f32, channels: SoundChannels) -> DecodedSound {
  let samples: Vec<f32> = (0..frames)
    .flat_map(|frame| {
      let sample: f32 = amplitude * (TAU * frequency * frame as f32 / rate as f32).sin();

      std::iter::repeat_n(sample, channels.get_count())
    })
    .collect();

  DecodedSound::new(rate, channels, samples)
}

/// Creates a 16-bit PCM WAV file of `samples`, interleaved over `channels`.
pub(crate) fn wav(rate: u32, channels: u16, samples: &[i16]) -> Arc<[u8]> {
  let data_length: u32 = (samples.len() * 2) as u32;
  let block_align: u16 = channels * 2;
  let mut bytes: Vec<u8> = Vec::with_capacity(44 + samples.len() * 2);

  bytes.extend_from_slice(b"RIFF");
  bytes.extend_from_slice(&(36 + data_length).to_le_bytes());
  bytes.extend_from_slice(b"WAVEfmt ");
  bytes.extend_from_slice(&16u32.to_le_bytes());
  bytes.extend_from_slice(&1u16.to_le_bytes());
  bytes.extend_from_slice(&channels.to_le_bytes());
  bytes.extend_from_slice(&rate.to_le_bytes());
  bytes.extend_from_slice(&(rate * u32::from(block_align)).to_le_bytes());
  bytes.extend_from_slice(&block_align.to_le_bytes());
  bytes.extend_from_slice(&16u16.to_le_bytes());
  bytes.extend_from_slice(b"data");
  bytes.extend_from_slice(&data_length.to_le_bytes());

  for sample in samples {
    bytes.extend_from_slice(&sample.to_le_bytes());
  }

  bytes.into()
}

/// Streams the sound in `bytes` from `frame`, with the format from its header.
pub(crate) fn stream(bytes: Arc<[u8]>, frame: u64, is_looped: bool) -> StreamReader {
  let format: SoundFormat = SoundDecoder::open(Arc::clone(&bytes))
    .expect("the sound opens")
    .get_format();

  SoundStream::start(bytes, format, SoundStreamStart { frame, is_looped }).expect("the stream starts")
}

/// Creates a mono ramp of `frames` samples, each its own index wrapped to 16 bits, so a sample identifies its frame.
pub(crate) fn ramp(frames: usize) -> Vec<i16> {
  (0..frames).map(|frame| (frame as u16).cast_signed()).collect()
}

/// Creates a source that loops `sound` from its start.
pub(crate) fn looped(sound: &Arc<DecodedSound>) -> VoiceSource {
  VoiceSource::Decoded {
    sound: Arc::clone(sound),
    start_frame: 0,
    is_looped: true,
  }
}

/// Creates a source that plays `sound` once from its start.
pub(crate) fn once(sound: &Arc<DecodedSound>) -> VoiceSource {
  VoiceSource::Decoded {
    sound: Arc::clone(sound),
    start_frame: 0,
    is_looped: false,
  }
}

/// Plays `count` looping voices of `sound` over every bus, every tenth audible and the rest at zero gain.
pub(crate) fn play_voices(engine: &mut AudioEngine, sound: &Arc<DecodedSound>, count: usize) -> Vec<AudioVoiceId> {
  (0..count)
    .map(|index| {
      engine
        .play(AudioPlay {
          gain: if index % 10 == 0 { 0.01 } else { 0.0 },
          ..AudioPlay::new(looped(sound), AudioBus::ALL[index % AudioBus::COUNT])
        })
        .expect("a voice starts")
    })
    .collect()
}

pub(crate) fn engine(voices_count: usize) -> AudioEngineParts {
  AudioEngineParts::new(AudioEngineSettings {
    voices_count,
    ..AudioEngineSettings::default()
  })
}

/// Returns the root mean square of the left channel of interleaved stereo `samples`.
pub(crate) fn rms_left(samples: &[f32]) -> f32 {
  let lefts: Vec<f32> = samples.iter().step_by(2).copied().collect();

  (lefts.iter().map(|sample| sample * sample).sum::<f32>() / lefts.len() as f32).sqrt()
}

/// Returns the upward zero crossings per second of the left channel of interleaved stereo `samples` at `rate`.
pub(crate) fn frequency_left(samples: &[f32], rate: u32) -> f32 {
  let lefts: Vec<f32> = samples.iter().step_by(2).copied().collect();
  let crossings: usize = lefts.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count();

  crossings as f32 * rate as f32 / lefts.len() as f32
}
