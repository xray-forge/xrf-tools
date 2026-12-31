use std::sync::Arc;

use xrf_error::XrfResult;

use crate::lossless::lossless_decoder::LosslessDecoder;
use crate::vorbis::vorbis_decoder::VorbisDecoder;

/// Decoder of a sound in any format: Ogg/Vorbis, which X-Ray's games ship, or WAV and FLAC, which sounds are authored
/// in.
pub enum SoundSource {
  Vorbis(VorbisDecoder<Arc<[u8]>>),
  Lossless(LosslessDecoder),
}

impl SoundSource {
  /// Opens the sound in `bytes`, as Ogg/Vorbis when [`VorbisDecoder::is_ogg`] says so and as WAV or FLAC otherwise.
  ///
  /// # Errors
  ///
  /// Returns an error when the chosen decoder cannot open the bytes.
  pub fn open(bytes: Arc<[u8]>) -> XrfResult<Self> {
    if VorbisDecoder::<Arc<[u8]>>::is_ogg(&bytes) {
      Ok(Self::Vorbis(VorbisDecoder::open(bytes)?))
    } else {
      Ok(Self::Lossless(LosslessDecoder::open(bytes)?))
    }
  }

  pub fn get_sample_rate(&self) -> u32 {
    match self {
      Self::Vorbis(decoder) => decoder.get_sample_rate(),
      Self::Lossless(decoder) => decoder.get_sample_rate(),
    }
  }

  pub fn get_channels(&self) -> u16 {
    match self {
      Self::Vorbis(decoder) => decoder.get_channels(),
      Self::Lossless(decoder) => decoder.get_channels(),
    }
  }

  /// Returns the frames per channel: `ov_pcm_total` for Vorbis, the track's stated length for WAV and FLAC.
  pub fn get_samples_count(&self) -> u64 {
    match self {
      Self::Vorbis(decoder) => decoder.get_samples_count(),
      Self::Lossless(decoder) => decoder.get_samples_count(),
    }
  }

  /// Moves to a packet starting at or before `frame`.
  ///
  /// # Errors
  ///
  /// Returns an error when the decoder cannot seek there.
  pub fn seek(&mut self, frame: u64) -> XrfResult<()> {
    match self {
      Self::Vorbis(decoder) => decoder.seek(frame),
      Self::Lossless(decoder) => decoder.seek(frame),
    }
  }

  /// Decodes the next packet into `samples`, interleaved, and returns its first frame, or `None` at the end.
  ///
  /// # Errors
  ///
  /// Returns an error when the sound cannot be read or decoded further.
  pub fn decode_next(&mut self, samples: &mut Vec<f32>) -> XrfResult<Option<u64>> {
    match self {
      Self::Vorbis(decoder) => decoder.decode_next(samples),
      Self::Lossless(decoder) => decoder.decode_next(samples),
    }
  }
}
