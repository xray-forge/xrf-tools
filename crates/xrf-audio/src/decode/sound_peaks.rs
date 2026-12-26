use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};

use crate::decode::sound_decoder::SoundDecoder;

/// Waveform of a sound: the loudest sample over every channel in each equal stretch of its frames, with its duration.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundPeaks {
  /// Largest absolute sample of each stretch, from 0 to 1.
  pub peaks: Vec<f32>,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
}

impl SoundPeaks {
  /// Most stretches of a waveform. It is far past any drawn width, and keeps a large `count` with a false header length
  /// from forcing a huge allocation.
  pub const MAX_COUNT: usize = 1 << 16;

  /// Reads the peaks of `count` stretches of the sound in `bytes`, streaming it rather than holding it whole. A sound
  /// shorter than `count` frames gives one peak per frame.
  ///
  /// # Errors
  ///
  /// Returns an error when `count` exceeds [`Self::MAX_COUNT`], the bytes are not a sound [`SoundDecoder`] opens, or
  /// its audio fails to decode.
  pub fn read(bytes: Arc<[u8]>, count: usize) -> XrfResult<Self> {
    if count > Self::MAX_COUNT {
      return Err(XrfError::invalid(format!(
        "A waveform of {count} stretches was asked for, past the {} one is read in",
        Self::MAX_COUNT
      )));
    }

    let mut decoder: SoundDecoder = SoundDecoder::open(bytes)?;
    let channels: usize = decoder.get_channels().get_count();
    let frames_count: u64 = decoder.get_frames_count();
    let count: usize = count
      .max(1)
      .min(usize::try_from(frames_count).unwrap_or(usize::MAX).max(1));
    let mut peaks: Vec<f32> = vec![0.0; count];
    let mut packet: Vec<f32> = Vec::new();
    let mut frame: u64 = 0;

    while decoder.decode_next(&mut packet)? {
      for samples in packet.chunks_exact(channels) {
        let stretch: usize = Self::get_stretch(frame, frames_count, count);
        let loudest: f32 = samples
          .iter()
          .fold(0.0, |loudest: f32, sample| loudest.max(sample.abs()));

        peaks[stretch] = peaks[stretch].max(loudest.min(1.0));
        frame += 1;
      }
    }

    Ok(Self {
      peaks,
      duration: decoder.get_duration(),
    })
  }

  fn get_stretch(frame: u64, frames_count: u64, count: usize) -> usize {
    let stretch: u128 = u128::from(frame) * count as u128 / u128::from(frames_count.max(1));

    usize::try_from(stretch).unwrap_or(usize::MAX).min(count - 1)
  }
}
