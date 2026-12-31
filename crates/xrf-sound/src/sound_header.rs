use std::sync::Arc;
use std::time::Duration;

use xrf_error::XrfResult;

use crate::lossless::lossless_decoder::LosslessDecoder;
use crate::vorbis::vorbis_decoder::VorbisDecoder;
use crate::vorbis::vorbis_file::VorbisFile;

/// Channels and length of a sound in any format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundHeader {
  pub channels: u16,
  pub sample_rate: u32,
  /// Samples per channel.
  pub samples_count: u64,
}

impl SoundHeader {
  /// Reads the header of the sound in `bytes` without decoding its audio. The format is told as
  /// [`crate::SoundSource::open`] tells it.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no sound of that format, or it states no length.
  pub fn read_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    if VorbisDecoder::<Arc<[u8]>>::is_ogg(bytes) {
      Ok(Self::from(&VorbisFile::read_from_bytes(bytes)?))
    } else {
      Ok(Self::from(&LosslessDecoder::open(Arc::from(bytes))?))
    }
  }

  /// Reads the header as [`Self::read_from_bytes`] does, and decodes the whole audio to check it.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_from_bytes`], or an error when a part of the audio does not decode or is
  /// missing.
  pub fn read_strictly_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    if VorbisDecoder::<Arc<[u8]>>::is_ogg(bytes) {
      Ok(Self::from(&VorbisFile::read_strictly_from_bytes(bytes)?))
    } else {
      let mut decoder: LosslessDecoder = LosslessDecoder::open(Arc::from(bytes))?;

      decoder.check()?;

      Ok(Self::from(&decoder))
    }
  }

  /// Returns the sound's length.
  pub fn get_duration(&self) -> Duration {
    let sample_rate: u64 = u64::from(self.sample_rate);
    let nanoseconds: u64 = (self.samples_count % sample_rate) * 1_000_000_000 / sample_rate;

    Duration::new(
      self.samples_count / sample_rate,
      u32::try_from(nanoseconds).expect("a remainder of a second is under a billion nanoseconds"),
    )
  }
}

impl From<&VorbisFile> for SoundHeader {
  fn from(file: &VorbisFile) -> Self {
    Self {
      channels: file.channels,
      sample_rate: file.sample_rate,
      samples_count: file.samples_count,
    }
  }
}

impl From<&LosslessDecoder> for SoundHeader {
  fn from(decoder: &LosslessDecoder) -> Self {
    Self {
      channels: decoder.get_channels(),
      sample_rate: decoder.get_sample_rate(),
      samples_count: decoder.get_samples_count(),
    }
  }
}
