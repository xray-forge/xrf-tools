use std::io::{Cursor, Read, Seek};
use std::path::Path;
use std::time::Duration;

use ogg::reading::PacketReader;
use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, format_path};

use crate::sound_metadata::SoundMetadata;
use crate::vorbis::vorbis_stream::VorbisStream;
use crate::xray::xray_sound_comment_version::XraySoundCommentVersion;
use crate::xray::xray_sound_parameters::XraySoundParameters;

/// Properties the engine reads from an Ogg/Vorbis sound when it loads it, `CSoundRender_Source::LoadWave`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundFile {
  pub channels: u16,
  pub sample_rate: u32,
  /// Samples per channel, `ov_pcm_total`: the granule position of the stream's last page.
  pub samples_count: u64,
  pub metadata: SoundMetadata,
}

impl SoundFile {
  /// Bytes [`Self::read_parameters_from_head`] needs from a sound's start. They cover the first two Ogg pages, which
  /// end within 4.3 KB in every shipped sound.
  pub const PARAMETERS_HEAD_SIZE: usize = 8 * 1024;

  /// Reads the Ogg/Vorbis headers and X-Ray metadata of a sound file, without checking the audio payload.
  ///
  /// A successful read means libvorbis opens the headers. Use [`Self::read_strictly_from_path`] to decode the audio
  /// too.
  pub fn read_from_path<P>(path: P) -> XrfResult<Self>
  where
    P: AsRef<Path>,
  {
    Self::read_from_path_with_strictness(path, false)
  }

  /// Reads a sound held in memory, as [`Self::read_from_path`] does.
  pub fn read_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    Self::read_from(Cursor::new(bytes), false).map_err(Self::new_memory_error)
  }

  /// Reads the parameters the engine plays a sound with from its first [`Self::PARAMETERS_HEAD_SIZE`] bytes, or from
  /// all of a shorter sound.
  ///
  /// # Errors
  ///
  /// Returns an error when `head` ends before the page that holds the comment header does, or a header is invalid.
  pub fn read_parameters_from_head(head: &[u8]) -> XrfResult<XraySoundParameters> {
    VorbisStream::read_comment(&mut PacketReader::new(Cursor::new(head)))
      .and_then(|comment| SoundMetadata::read(&comment))
      .map(|metadata| metadata.get_parameters())
      .map_err(|error| XrfError::invalid(format!("Failed to read sound parameters: {error}")))
  }

  /// Reads a sound file and decodes its whole audio stream to check it.
  pub fn read_strictly_from_path<P>(path: P) -> XrfResult<Self>
  where
    P: AsRef<Path>,
  {
    Self::read_from_path_with_strictness(path, true)
  }

  /// Reads a sound held in memory and decodes its whole audio stream to check it.
  pub fn read_strictly_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    Self::read_from(Cursor::new(bytes), true).map_err(Self::new_memory_error)
  }

  /// Returns the sound's bytes with `parameters` as its X-Ray comment, the version 3 block
  /// `CSoundManager::MakeGameSound` writes.
  ///
  /// A first comment that is an X-Ray block is replaced. Any other first comment, every later comment and the audio
  /// packets are kept.
  ///
  /// # Errors
  ///
  /// Returns an error for parameters [`XraySoundParameters::validate`] refuses, and for bytes that
  /// [`Self::read_from_bytes`] does not read or that carry a second Ogg stream.
  pub fn write_parameters(bytes: &[u8], parameters: &XraySoundParameters) -> XrfResult<Vec<u8>> {
    let xray_comment: Vec<u8> = parameters.write()?;

    Self::rewrite_comment(bytes, xray_comment)
      .map_err(|error| XrfError::invalid(format!("Failed to write sound parameters: {error}")))
  }

  /// Returns the sound's length, `CSoundRender_Source::length_sec`.
  pub fn get_duration(&self) -> Duration {
    let sample_rate: u64 = u64::from(self.sample_rate);
    let nanoseconds: u64 = (self.samples_count % sample_rate) * 1_000_000_000 / sample_rate;

    Duration::new(
      self.samples_count / sample_rate,
      u32::try_from(nanoseconds).expect("a remainder of a second is under a billion nanoseconds"),
    )
  }

  fn read_from_path_with_strictness<P>(path: P, is_strict: bool) -> XrfResult<Self>
  where
    P: AsRef<Path>,
  {
    let path: &Path = path.as_ref();

    File::open(path)
      .map_err(|error| format!("Could not open sound: {error}"))
      .and_then(|file| Self::read_from(file, is_strict))
      .map_err(|error| XrfError::invalid(format!("Failed to read sound {}: {error}", format_path(path))))
  }

  /// Reads a sound for both the path and the in-memory readers.
  fn read_from<R: Read + Seek>(source: R, is_strict: bool) -> Result<Self, String> {
    let mut reader: PacketReader<R> = PacketReader::new(source);
    let stream: VorbisStream = VorbisStream::read(&mut reader)?;
    let metadata: SoundMetadata = SoundMetadata::read(&stream.comment)?;

    if is_strict {
      stream.decode(&mut reader)?;
    }

    Ok(Self {
      channels: stream.identification.channels,
      sample_rate: stream.identification.sample_rate,
      samples_count: stream.read_samples_count(&mut reader.into_inner())?,
      metadata,
    })
  }

  fn rewrite_comment(bytes: &[u8], xray_comment: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut reader: PacketReader<Cursor<&[u8]>> = PacketReader::new(Cursor::new(bytes));
    let mut stream: VorbisStream = VorbisStream::read(&mut reader)?;

    stream
      .comment
      .set_first(xray_comment, |first| XraySoundCommentVersion::read(first).is_some());

    stream.rewrite(&mut reader)
  }

  fn new_memory_error(error: String) -> XrfError {
    XrfError::invalid(format!("Failed to read sound from memory: {error}"))
  }
}
