use std::io::Cursor;
use std::sync::Arc;

use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::{MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::Timestamp;
use xrf_error::{XrfError, XrfResult};

/// Decoder of a WAV or a FLAC, the formats that sounds are authored in, packet by packet through symphonia, with the
/// interface of [`crate::VorbisDecoder`].
pub struct LosslessDecoder {
  reader: Box<dyn FormatReader>,
  decoder: Box<dyn AudioDecoder>,
  track_id: u32,
  sample_rate: u32,
  channels: u16,
  samples_count: u64,
}

impl LosslessDecoder {
  /// Opens the sound in `bytes` at its first frame.
  ///
  /// # Errors
  ///
  /// Returns an error when symphonia does not read the container, or it has no audio track with a sample rate and a
  /// length.
  pub fn open(bytes: Arc<[u8]>) -> XrfResult<Self> {
    let stream: MediaSourceStream<'static> =
      MediaSourceStream::new(Box::new(Cursor::new(bytes)), MediaSourceStreamOptions::default());
    let reader: Box<dyn FormatReader> = symphonia::default::get_probe()
      .probe(
        &Hint::new(),
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
      )
      .map_err(|error| Self::new_error("Could not open sound", &error))?;
    let track = reader
      .default_track(TrackType::Audio)
      .ok_or_else(|| XrfError::invalid("Sound has no audio track"))?;
    let Some(CodecParameters::Audio(parameters)) = track.codec_params.as_ref() else {
      return Err(XrfError::invalid("Sound's track carries no audio codec parameters"));
    };
    let sample_rate: u32 = parameters
      .sample_rate
      .filter(|rate| *rate > 0)
      .ok_or_else(|| XrfError::invalid("Sound has no sample rate"))?;
    let channels: u16 = parameters
      .channels
      .as_ref()
      .map_or(Ok(0), |channels| u16::try_from(channels.count()))
      .map_err(|_| XrfError::invalid("Sound has more channels than a sound can"))?;
    let samples_count: u64 = track
      .num_frames
      .ok_or_else(|| XrfError::invalid("Sound does not state its length"))?;
    let track_id: u32 = track.id;
    let decoder: Box<dyn AudioDecoder> = symphonia::default::get_codecs()
      .make_audio_decoder(parameters, &AudioDecoderOptions::default())
      .map_err(|error| Self::new_error("Could not open sound's decoder", &error))?;

    Ok(Self {
      reader,
      decoder,
      track_id,
      sample_rate,
      channels,
      samples_count,
    })
  }

  pub fn get_sample_rate(&self) -> u32 {
    self.sample_rate
  }

  pub fn get_channels(&self) -> u16 {
    self.channels
  }

  /// Returns the samples per channel, the track's stated length.
  pub fn get_samples_count(&self) -> u64 {
    self.samples_count
  }

  /// Moves to the packet that holds `frame`, which may start before it.
  ///
  /// # Errors
  ///
  /// Returns an error when the container cannot seek there.
  pub fn seek(&mut self, frame: u64) -> XrfResult<()> {
    self
      .reader
      .seek(
        SeekMode::Accurate,
        SeekTo::Timestamp {
          ts: Timestamp::new(i64::try_from(frame).unwrap_or(i64::MAX)),
          track_id: self.track_id,
        },
      )
      .map_err(|error| Self::new_error("Could not seek in sound", &error))?;
    self.decoder.reset();

    Ok(())
  }

  /// Decodes the next packet into `samples`, interleaved, replacing their contents, and returns its first frame. At the
  /// end of the track it returns `None`. A packet the codec refuses as corrupt is skipped.
  ///
  /// # Errors
  ///
  /// Returns an error when the container cannot be read further, the codec fails permanently, or a packet's channel
  /// count is not the track's.
  pub fn decode_next(&mut self, samples: &mut Vec<f32>) -> XrfResult<Option<u64>> {
    loop {
      let packet = match self.reader.next_packet() {
        Ok(Some(packet)) => packet,
        Ok(None) => return Ok(None),
        Err(error) => return Err(Self::new_error("Could not read sound", &error)),
      };

      if packet.track_id != self.track_id {
        continue;
      }

      let first_frame: u64 = u64::try_from(packet.pts.get()).unwrap_or(0);
      let buffer = match self.decoder.decode(&packet) {
        Ok(buffer) => buffer,
        Err(SymphoniaError::DecodeError(_)) => continue,
        Err(error) => return Err(Self::new_error("Could not decode sound", &error)),
      };

      if buffer.num_planes() != usize::from(self.channels) {
        return Err(XrfError::invalid(format!(
          "Sound packet decoded {} channels, not the track's {}",
          buffer.num_planes(),
          self.channels
        )));
      }

      buffer.copy_to_vec_interleaved(samples);

      return Ok(Some(first_frame));
    }
  }

  /// Decodes every packet from here to the end, and checks that they make up the stated length.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::decode_next`], or an error when samples are missing, as in a file that was cut.
  pub(crate) fn check(&mut self) -> XrfResult {
    let mut samples: Vec<f32> = Vec::new();
    let mut decoded: u64 = 0;

    while self.decode_next(&mut samples)?.is_some() {
      decoded += (samples.len() / usize::from(self.channels).max(1)) as u64;
    }

    if decoded < self.samples_count {
      return Err(XrfError::invalid(format!(
        "Sound decodes to {decoded} samples of the {} it states",
        self.samples_count
      )));
    }

    Ok(())
  }

  fn new_error(context: &str, error: &SymphoniaError) -> XrfError {
    XrfError::invalid(format!("{context}: {error}"))
  }
}
