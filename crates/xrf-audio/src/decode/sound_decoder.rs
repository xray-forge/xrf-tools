use std::sync::Arc;
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};
use xrf_sound::SoundSource;

use crate::decode::sound_channels::SoundChannels;
use crate::decode::sound_format::SoundFormat;

/// Decoder of a sound's audio, one packet at a time: Ogg/Vorbis as the game ships it, or WAV or FLAC as sounds are
/// authored.
pub struct SoundDecoder {
  source: SoundSource,
  sample_rate: u32,
  channels: SoundChannels,
  frames_count: u64,
  /// First frame the next decoded packet may give. A seek can land on a packet that starts earlier; the frames before
  /// this one are dropped.
  next_frame: u64,
  /// Set by a seek to the sound's end, which containers refuse as out of range, so nothing is left to decode.
  is_at_end: bool,
}

impl SoundDecoder {
  /// Opens the sound in `bytes` at its first frame.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are neither an Ogg/Vorbis sound libvorbis opens nor a WAV or FLAC symphonia
  /// reads, or the sound has no sample rate, no length, or other than one or two channels.
  pub fn open(bytes: Arc<[u8]>) -> XrfResult<Self> {
    let source: SoundSource = SoundSource::open(bytes)?;
    let channels_count: usize = usize::from(source.get_channels());
    let channels: SoundChannels = SoundChannels::from_count(channels_count)
      .ok_or_else(|| XrfError::invalid(format!("Sound has {channels_count} channels, not one or two")))?;

    Ok(Self {
      sample_rate: source.get_sample_rate(),
      channels,
      frames_count: source.get_samples_count(),
      source,
      next_frame: 0,
      is_at_end: false,
    })
  }

  pub fn get_sample_rate(&self) -> u32 {
    self.sample_rate
  }

  pub fn get_channels(&self) -> SoundChannels {
    self.channels
  }

  /// Returns the number of frames in each channel: `ov_pcm_total` for Ogg/Vorbis, as the engine counts them, or the
  /// track's stated length for WAV and FLAC.
  ///
  /// Decoding is not cut to it: [`Self::decode_next`] gives every frame the container holds.
  pub fn get_frames_count(&self) -> u64 {
    self.frames_count
  }

  pub fn get_duration(&self) -> Duration {
    Duration::from_secs_f64(self.frames_count as f64 / f64::from(self.sample_rate))
  }

  /// Returns the sound's rate, channels and length.
  pub fn get_format(&self) -> SoundFormat {
    SoundFormat {
      sample_rate: self.sample_rate,
      channels: self.channels,
      frames_count: self.frames_count,
    }
  }

  /// Seeks to `frame`, so the next decoded samples start exactly there. A frame at or past the sound's end leaves
  /// nothing to decode.
  ///
  /// # Errors
  ///
  /// Returns an error when the container cannot seek to it.
  pub fn seek(&mut self, frame: u64) -> XrfResult<()> {
    self.is_at_end = frame >= self.frames_count;

    if self.is_at_end {
      self.next_frame = self.frames_count;
      return Ok(());
    }

    self.source.seek(frame)?;
    self.next_frame = frame;

    Ok(())
  }

  /// Decodes the next packet of audio into `samples`, interleaved, replacing its contents. Returns `false` with
  /// `samples` empty once no audio is left.
  ///
  /// A corrupt packet is skipped, as players do; any other failure ends the decode. A non-finite sample becomes
  /// silence.
  ///
  /// # Errors
  ///
  /// Returns an error when the container cannot be read further or the codec fails for good.
  pub fn decode_next(&mut self, samples: &mut Vec<f32>) -> XrfResult<bool> {
    let channels: usize = self.channels.get_count();

    if self.is_at_end {
      samples.clear();
      return Ok(false);
    }

    while let Some(first_frame) = self.source.decode_next(samples)? {
      let skipped: usize = usize::try_from(self.next_frame.saturating_sub(first_frame)).unwrap_or(usize::MAX);

      samples.drain(..(skipped * channels).min(samples.len()));
      self.next_frame = self.next_frame.max(first_frame) + (samples.len() / channels) as u64;

      // A float file can hold NaN or infinity, which would reach the device and stay in the reverb's state.
      for sample in samples.iter_mut().filter(|sample| !sample.is_finite()) {
        *sample = 0.0;
      }

      if !samples.is_empty() {
        return Ok(true);
      }
    }

    samples.clear();

    Ok(false)
  }
}
